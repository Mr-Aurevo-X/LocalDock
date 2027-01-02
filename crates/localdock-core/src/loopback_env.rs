// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
use crate::launch_resolve;
use std::net::IpAddr;
use std::path::Path;

// Loopback only: what runs in the dock stays in the dock.
const LOOPBACK_HOST: &str = "127.0.0.1";

enum Framework {
    Vite,
    Next,
    Uvicorn,
}

impl Framework {
    fn host_flag(&self) -> (&'static str, Option<&'static str>) {
        match self {
            Framework::Vite | Framework::Uvicorn => ("--host", None),
            Framework::Next => ("-H", None),
        }
    }
}

fn normalize_framework_token(value: &str) -> String {
    let basename = value.rsplit(['/', '\\']).next().unwrap_or(value);
    let lower = basename.to_ascii_lowercase();

    for suffix in [".cmd", ".bat", ".exe", ".js", ".mjs"] {
        if let Some(stripped) = lower.strip_suffix(suffix) {
            return stripped.to_string();
        }
    }

    lower
}

fn contains_token(command: &str, args: &[String], token: &str) -> bool {
    normalize_framework_token(command) == token
        || args
            .iter()
            .any(|arg| normalize_framework_token(arg) == token)
}

fn detect_framework(command: &str, args: &[String]) -> Option<Framework> {
    if contains_token(command, args, "vite") {
        Some(Framework::Vite)
    } else if contains_token(command, args, "next") {
        Some(Framework::Next)
    } else if contains_token(command, args, "uvicorn") {
        Some(Framework::Uvicorn)
    } else {
        None
    }
}

fn is_loopback_host(value: &str) -> bool {
    let trimmed = value.trim().trim_matches(|c| c == '[' || c == ']');
    if trimmed.eq_ignore_ascii_case("localhost") {
        return true;
    }
    trimmed
        .parse::<IpAddr>()
        .map(|ip| ip.is_loopback())
        .unwrap_or(false)
}

fn is_host_flag(arg: &str, long: &str, short: Option<&str>) -> bool {
    arg == long || short.is_some_and(|s| arg == s)
}

fn rewrite_inline_host(arg: &str, long: &str, short: Option<&str>) -> Option<String> {
    let long_prefix = format!("{long}=");
    if let Some(value) = arg.strip_prefix(&long_prefix) {
        return Some(if is_loopback_host(value) {
            arg.to_string()
        } else {
            format!("{long}={LOOPBACK_HOST}")
        });
    }
    if let Some(short) = short {
        let short_prefix = format!("{short}=");
        if let Some(value) = arg.strip_prefix(&short_prefix) {
            return Some(if is_loopback_host(value) {
                arg.to_string()
            } else {
                format!("{short}={LOOPBACK_HOST}")
            });
        }
    }
    None
}

fn extend_args(args: &[String], framework: Framework) -> Vec<String> {
    let (long, short) = framework.host_flag();
    rewrite_or_inject_host(args, long, short)
}

fn rewrite_or_inject_host(args: &[String], long: &str, short: Option<&str>) -> Vec<String> {
    let mut out = Vec::with_capacity(args.len() + 2);
    let mut found_valued = false;
    let mut idx = 0;

    while idx < args.len() {
        let arg = &args[idx];
        if let Some(rewritten) = rewrite_inline_host(arg, long, short) {
            out.push(rewritten);
            found_valued = true;
            idx += 1;
            continue;
        }

        if is_host_flag(arg, long, short) {
            out.push(arg.clone());
            if let Some(next) = args.get(idx + 1) {
                if !next.starts_with('-') {
                    if is_loopback_host(next) {
                        out.push(next.clone());
                    } else {
                        out.push(LOOPBACK_HOST.to_string());
                    }
                    found_valued = true;
                    idx += 2;
                    continue;
                }
            }
            out.push(LOOPBACK_HOST.to_string());
            found_valued = true;
            idx += 1;
            continue;
        }

        out.push(arg.clone());
        idx += 1;
    }

    if !found_valued {
        out.push(long.to_string());
        out.push(LOOPBACK_HOST.to_string());
    }
    out
}

pub fn apply_loopback(
    command: &str,
    args: &[String],
    preferred_port: Option<u16>,
) -> (Vec<(String, String)>, Vec<String>) {
    let mut env = vec![
        ("HOST".to_string(), LOOPBACK_HOST.to_string()),
        ("HOSTNAME".to_string(), LOOPBACK_HOST.to_string()),
    ];
    if let Some(port) = preferred_port {
        env.push(("PORT".to_string(), port.to_string()));
    }

    let out_args = match detect_framework(command, args) {
        Some(framework) => extend_args(args, framework),
        None => args.to_vec(),
    };

    (env, out_args)
}

/// Like [`apply_loopback`], for a command run in `cwd`: when it starts a
/// package.json script, the address is handed to the tool that script runs.
/// Nothing is added when it might reach another program.
pub fn apply_loopback_in(
    cwd: &Path,
    command: &str,
    args: &[String],
    preferred_port: Option<u16>,
) -> (Vec<(String, String)>, Vec<String>) {
    let (env, generic) = apply_loopback(command, args, preferred_port);
    let npm = match normalize_framework_token(command).as_str() {
        "npm" => true,
        "pnpm" | "yarn" | "bun" => false,
        _ => return (env, generic),
    };
    // npm never hands its own arguments over to a tool; the others do, when
    // what they are given is not a script.
    let out =
        script_call(cwd, npm, args).unwrap_or_else(|| if npm { args.to_vec() } else { generic });
    (env, out)
}

/// The arguments of a call that starts a package.json script. `None` when the
/// call starts no script.
fn script_call(cwd: &Path, npm: bool, args: &[String]) -> Option<Vec<String>> {
    let first = args.first()?.as_str();
    let (name, used) = match first {
        "run" | "run-script" => (args.get(1)?.as_str(), 2),
        "start" if npm => (first, 1),
        _ if !npm => (first, 1),
        _ => return None,
    };
    let script = launch_resolve::read_package_script(cwd, name)?;
    Some(forward_host(npm, args, used, &script).unwrap_or_else(|| args.to_vec()))
}

/// `args` with the address for the tool of `script`; `used` counts the words
/// that name the script. `None` when it cannot be passed safely.
fn forward_host(npm: bool, args: &[String], used: usize, script: &str) -> Option<Vec<String>> {
    let tool = script_tool(script)?;
    let separator = args[used..]
        .iter()
        .position(|arg| arg == "--")
        .map(|at| used + at);
    let own = &args[..separator.unwrap_or(args.len())];
    if own.iter().any(|arg| runs_elsewhere(arg)) {
        return None;
    }
    // npm passes on what follows "--"; the others pass on everything.
    let (mut out, tail) = match (npm, separator) {
        (true, Some(at)) => (args[..=at].to_vec(), &args[at + 1..]),
        (true, None) => ([args, &["--".to_string()]].concat(), &[][..]),
        (false, None) => (args[..used].to_vec(), &args[used..]),
        (false, Some(_)) => return None,
    };
    let (long, short) = tool.host_flag();
    out.extend(rewrite_or_inject_host(tail, long, short));
    Some(out)
}

/// Options that start the script of another folder than the one read here.
fn runs_elsewhere(arg: &str) -> bool {
    let flag = arg.split('=').next().unwrap_or(arg);
    matches!(
        flag,
        "-w" | "--workspace" | "--workspaces" | "--prefix" | "-C" | "--dir" | "--filter" | "--cwd"
    )
}

/// The server a package.json script starts, when arguments added at its end are
/// sure to reach it and it does not say itself where to listen.
fn script_tool(script: &str) -> Option<Framework> {
    // Several programs, or a redirection.
    if script.contains(['&', '|', ';', '<', '>', '`', '\n', '\r']) || script.contains("$(") {
        return None;
    }
    let mut words = script.split_whitespace().skip_while(|word| {
        normalize_framework_token(word) == "cross-env" || is_env_assignment(word)
    });
    let tool = normalize_framework_token(words.next()?);
    let rest: Vec<&str> = words.collect();
    if rest
        .iter()
        .any(|word| *word == "--" || word.starts_with("--host") || word.starts_with("-H"))
    {
        return None;
    }
    match tool.as_str() {
        "vite"
            if !rest
                .iter()
                .any(|word| matches!(*word, "build" | "optimize")) =>
        {
            Some(Framework::Vite)
        }
        "next"
            if rest
                .first()
                .is_none_or(|word| word.starts_with('-') || matches!(*word, "dev" | "start")) =>
        {
            Some(Framework::Next)
        }
        "uvicorn" => Some(Framework::Uvicorn),
        _ => None,
    }
}

fn is_env_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(key, _)| {
        !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_framework_from_npx_vite() {
        assert!(matches!(
            detect_framework("npx", &["vite".into()]),
            Some(Framework::Vite)
        ));
    }
}
