// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
use localdock_core::loopback_env::{apply_loopback, apply_loopback_in};
use std::sync::atomic::{AtomicUsize, Ordering};

#[test]
fn injects_host_env() {
    let (env, args) = apply_loopback("npm", &["run".into(), "dev".into()], Some(5173));
    assert!(env.iter().any(|(k, v)| k == "HOST" && v == "127.0.0.1"));
    assert!(env.iter().any(|(k, v)| k == "HOSTNAME" && v == "127.0.0.1"));
    assert!(env.iter().any(|(k, v)| k == "PORT" && v == "5173"));
    assert_eq!(args, vec!["run", "dev"]);
}

#[test]
fn vite_gets_host_flag_when_command_is_vite() {
    let (_env, args) = apply_loopback("vite", &[], Some(5173));
    assert!(args.windows(2).any(|w| w == ["--host", "127.0.0.1"]));
}

#[test]
fn vite_windows_shim_gets_host_flag() {
    let (_env, args) = apply_loopback(
        "C:\\Projects\\node_modules\\.bin\\vite.cmd",
        &[],
        Some(5173),
    );
    assert!(args.windows(2).any(|w| w == ["--host", "127.0.0.1"]));
}

#[test]
fn next_gets_h_flag_when_command_is_next() {
    let (_env, args) = apply_loopback("next", &["dev".into()], Some(3000));
    assert!(args.windows(2).any(|w| w == ["-H", "127.0.0.1"]));
}

#[test]
fn next_windows_exe_arg_gets_h_flag() {
    let (_env, args) = apply_loopback("npx", &["next.exe".into(), "dev".into()], Some(3000));
    assert!(args.windows(2).any(|w| w == ["-H", "127.0.0.1"]));
}

#[test]
fn uvicorn_gets_host_flag() {
    let (_env, args) = apply_loopback("uvicorn", &["main:app".into()], Some(8000));
    assert!(args.windows(2).any(|w| w == ["--host", "127.0.0.1"]));
}

#[test]
fn does_not_duplicate_existing_host_flag() {
    let (_env, args) = apply_loopback("vite", &["--host".into(), "127.0.0.1".into()], Some(5173));
    assert_eq!(args.iter().filter(|a| *a == "--host").count(), 1);
}

#[test]
fn bare_vite_host_flag_does_not_block_loopback_injection() {
    let (_env, args) = apply_loopback("vite", &["--host".into()], Some(5173));
    assert_eq!(args, vec!["--host", "127.0.0.1"]);
}

#[test]
fn bare_next_h_flag_does_not_block_loopback_injection() {
    let (_env, args) = apply_loopback("next", &["dev".into(), "-H".into()], Some(3000));
    assert_eq!(args, vec!["dev", "-H", "127.0.0.1"]);
}

#[test]
fn rewrites_inline_lan_host_flag_to_loopback() {
    let (_env, args) = apply_loopback("vite", &["--host=0.0.0.0".into()], Some(5173));
    assert_eq!(args, vec!["--host=127.0.0.1"]);
}

#[test]
fn rewrites_separate_lan_host_value_to_loopback() {
    let (_env, args) = apply_loopback("vite", &["--host".into(), "0.0.0.0".into()], Some(5173));
    assert_eq!(args, vec!["--host", "127.0.0.1"]);
}

#[test]
fn rewrites_next_lan_h_flag_to_loopback() {
    let (_env, args) = apply_loopback(
        "next",
        &["dev".into(), "-H".into(), "0.0.0.0".into()],
        Some(3000),
    );
    assert_eq!(args, vec!["dev", "-H", "127.0.0.1"]);
}

#[test]
fn rewrites_next_inline_lan_h_flag_to_loopback() {
    let (_env, args) = apply_loopback("next", &["dev".into(), "-H=0.0.0.0".into()], Some(3000));
    assert_eq!(args, vec!["dev", "-H=127.0.0.1"]);
}

#[test]
fn keeps_existing_loopback_host_without_a_second_flag() {
    let (_env, args) = apply_loopback("vite", &["--host=127.0.0.1".into()], Some(5173));
    assert_eq!(args, vec!["--host=127.0.0.1"]);
}

#[test]
fn omits_port_env_when_preferred_port_none() {
    let (env, _args) = apply_loopback("npm", &["run".into(), "dev".into()], None);
    assert!(env.iter().any(|(k, v)| k == "HOST" && v == "127.0.0.1"));
    assert!(!env.iter().any(|(k, _)| k == "PORT"));
}

// --- scripts started through a package manager --------------------------------

/// The arguments given to `command args` in a project whose package.json holds
/// these scripts.
fn forwarded(command: &str, args: &[&str], scripts: &[(&str, &str)]) -> Vec<String> {
    static N: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "ld-loopback-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let scripts: serde_json::Map<String, serde_json::Value> = scripts
        .iter()
        .map(|(k, v)| (k.to_string(), (*v).into()))
        .collect();
    let package = serde_json::json!({ "scripts": scripts });
    std::fs::write(dir.join("package.json"), package.to_string()).unwrap();
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    let (env, out) = apply_loopback_in(&dir, command, &args, Some(5173));
    assert!(env.iter().any(|(k, v)| k == "HOST" && v == "127.0.0.1"));
    std::fs::remove_dir_all(&dir).unwrap();
    out
}

#[test]
fn the_tool_of_a_script_gets_the_address_the_way_its_manager_forwards_it() {
    let dev = [("dev", "vite")];
    assert_eq!(
        forwarded("npm", &["run", "dev"], &dev),
        ["run", "dev", "--", "--host", "127.0.0.1"]
    );
    assert_eq!(
        forwarded("C:\\Program Files\\nodejs\\npm.cmd", &["run", "dev"], &dev),
        ["run", "dev", "--", "--host", "127.0.0.1"]
    );
    for manager in ["pnpm", "yarn", "bun"] {
        assert_eq!(
            forwarded(manager, &["run", "dev"], &dev),
            ["run", "dev", "--host", "127.0.0.1"],
            "{manager}"
        );
        assert_eq!(
            forwarded(manager, &["dev"], &dev),
            ["dev", "--host", "127.0.0.1"],
            "{manager}"
        );
    }
    assert_eq!(
        forwarded("npm", &["start"], &[("start", "next start")]),
        ["start", "--", "-H", "127.0.0.1"]
    );
    for (script, flag) in [
        ("vite --port 3000 --open", "--host"),
        ("vite preview", "--host"),
        ("cross-env NODE_ENV=development vite", "--host"),
        ("NODE_ENV=development vite serve", "--host"),
        ("next", "-H"),
        ("next dev --turbo -p 4000", "-H"),
        ("uvicorn main:app --reload", "--host"),
    ] {
        assert_eq!(
            forwarded("pnpm", &["run", "dev"], &[("dev", script)]),
            ["run", "dev", flag, "127.0.0.1"],
            "{script}"
        );
    }
    // A script that happens to carry the name of a tool.
    assert_eq!(
        forwarded("npm", &["run", "vite"], &[("vite", "vite")]),
        ["run", "vite", "--", "--host", "127.0.0.1"]
    );
}

#[test]
fn the_arguments_of_the_app_are_kept() {
    let dev = [("dev", "vite")];
    assert_eq!(
        forwarded("npm", &["run", "dev", "--", "--port", "5000"], &dev),
        ["run", "dev", "--", "--port", "5000", "--host", "127.0.0.1"]
    );
    assert_eq!(
        forwarded("npm", &["run", "dev", "--", "--host", "0.0.0.0"], &dev),
        ["run", "dev", "--", "--host", "127.0.0.1"]
    );
    assert_eq!(
        forwarded("pnpm", &["run", "dev", "--port", "5000"], &dev),
        ["run", "dev", "--port", "5000", "--host", "127.0.0.1"]
    );
    assert_eq!(
        forwarded("pnpm", &["vite"], &dev),
        ["vite", "--host", "127.0.0.1"],
        "not a script: the tool itself"
    );
}

#[test]
fn nothing_is_added_when_it_could_reach_another_program() {
    for script in [
        "vite && node api.js",
        "node api.js & vite",
        "vite | tee dev.log",
        "concurrently \"vite\" \"node api.js\"",
        "run-p dev:*",
        "node server.js",
        "echo vite",
        "vite build",
        "next build",
        "next lint",
        "vite -- extra",
        // The script already says where to listen.
        "vite --host",
        "vite --host 0.0.0.0",
        "vite --host=localhost",
        "next dev -H 0.0.0.0",
        "next dev --hostname 127.0.0.1",
    ] {
        assert_eq!(
            forwarded("npm", &["run", "dev"], &[("dev", script)]),
            ["run", "dev"],
            "{script}"
        );
    }
    let dev = [("dev", "vite")];
    for (manager, args) in [
        ("npm", vec!["run", "missing"]),
        ("npm", vec!["run", "dev", "-w", "web"]),
        ("npm", vec!["run", "dev", "--workspace=web"]),
        ("npm", vec!["exec", "vite"]),
        ("npm", vec!["install"]),
        ("pnpm", vec!["--filter", "web", "run", "dev"]),
        ("pnpm", vec!["run", "dev", "--", "--port", "5000"]),
    ] {
        assert_eq!(forwarded(manager, &args, &dev), args, "{manager} {args:?}");
    }
}
