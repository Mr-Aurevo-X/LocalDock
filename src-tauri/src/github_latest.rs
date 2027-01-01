// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
use localdock_core::host_exec;
use localdock_core::version::{is_remote_newer, normalize_version};
use serde::{Deserialize, Serialize};

const PRODUCT_REPO: &str = "MrAurevo/Hub-Dev";
const LATEST_API: &str = "https://api.github.com/repos/MrAurevo/Hub-Dev/releases/latest";
pub const RELEASES_PAGE: &str = "https://github.com/MrAurevo/Hub-Dev/releases/latest";
pub const REPO_PAGE: &str = "https://github.com/MrAurevo/Hub-Dev";

/// Owners accepted for a release page. The repositories are moving from Mr-Aurevo-X to MrAurevo:
/// GitHub redirects the old address, and `html_url` then names the new owner. Exact names only,
/// compared in lower case.
const RELEASE_OWNERS: [&str; 2] = ["mr-aurevo-x", "mraurevo"];

/// The repository was called LocalDock before Hub-Dev.
const RELEASE_REPOS: [&str; 2] = ["Hub-Dev", "LocalDock"];

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LatestCheck {
    pub ok: bool,
    pub skipped: bool,
    pub newer: bool,
    pub local: String,
    pub remote: String,
    pub html_url: String,
    pub repo: String,
}

pub fn check_latest(local_version: &str, enabled: bool) -> Result<LatestCheck, String> {
    let local = normalize_version(local_version);
    if !enabled {
        return Ok(LatestCheck {
            ok: true,
            skipped: true,
            newer: false,
            local,
            remote: String::new(),
            html_url: RELEASES_PAGE.to_string(),
            repo: PRODUCT_REPO.to_string(),
        });
    }

    let body = fetch_latest_json()?;
    parse_latest_body(&body, &local)
}

pub(crate) fn parse_latest_body(body: &str, local: &str) -> Result<LatestCheck, String> {
    let local = normalize_version(local);
    if body.trim().is_empty() {
        return Ok(no_remote_release(local));
    }
    let value: serde_json::Value = match serde_json::from_str(body) {
        Ok(value) => value,
        Err(err) => {
            if body.contains("404") || body.contains("Not Found") {
                return Ok(no_remote_release(local));
            }
            return Err(format!("github latest json: {err}"));
        }
    };
    let tag = value
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if tag.is_empty() {
        return Ok(no_remote_release(local));
    }
    let html = value
        .get("html_url")
        .and_then(|v| v.as_str())
        .filter(|url| is_release_url(url))
        .unwrap_or(RELEASES_PAGE)
        .to_string();
    let remote = normalize_version(&tag);

    Ok(LatestCheck {
        ok: true,
        skipped: false,
        newer: is_remote_newer(&remote, &local),
        local,
        remote,
        html_url: html,
        repo: PRODUCT_REPO.to_string(),
    })
}

fn no_remote_release(local: String) -> LatestCheck {
    LatestCheck {
        ok: true,
        skipped: false,
        newer: false,
        local,
        remote: String::new(),
        html_url: RELEASES_PAGE.to_string(),
        repo: PRODUCT_REPO.to_string(),
    }
}

fn fetch_latest_json() -> Result<String, String> {
    let mut cmd = host_exec::host_command(curl_bin(), &curl_args(), None, &[]);

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let output = cmd
        .output()
        .map_err(|err| format!("github latest fetch failed to start: {err}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "github latest fetch failed with status {}: {stderr}",
            output.status
        ));
    }

    String::from_utf8(output.stdout).map_err(|err| format!("github latest encoding: {err}"))
}

fn curl_bin() -> &'static str {
    #[cfg(windows)]
    {
        "curl.exe"
    }
    #[cfg(not(windows))]
    {
        "curl"
    }
}

/// `https://github.com/<accepted owner>/<accepted name>/releases…`, nothing else.
fn is_release_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://github.com/") else {
        return false;
    };
    let path = rest.split(['?', '#']).next().unwrap_or("");
    let mut parts = path.split('/');
    let owner = parts.next().unwrap_or("").to_ascii_lowercase();
    RELEASE_OWNERS.contains(&owner.as_str())
        && parts
            .next()
            .is_some_and(|repo| RELEASE_REPOS.contains(&repo))
        && parts.next() == Some("releases")
        && !parts.any(|part| part == "..")
}

/// A moved repository answers 301 towards `/repositories/<id>/…`: without `--location`, curl
/// hands over the "Moved Permanently" body, which reads as "no release".
fn curl_args() -> Vec<String> {
    vec![
        "-sS".into(),
        "--location".into(),
        "--proto-redir".into(),
        "=https".into(),
        "--max-redirs".into(),
        "3".into(),
        "--max-time".into(),
        "8".into(),
        "-H".into(),
        "Accept: application/vnd.github+json".into(),
        "-H".into(),
        format!(
            "User-Agent: LocalDock/{} (+{REPO_PAGE})",
            env!("CARGO_PKG_VERSION")
        ),
        LATEST_API.into(),
    ]
}

pub fn allowlisted_release_url(url: &str) -> Result<String, String> {
    let url = url.trim();
    if url == REPO_PAGE || is_release_url(url) {
        return Ok(url.to_string());
    }
    Err("only the PC Command | Dev GitHub repo / releases URLs are allowed".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_latest_body_treats_not_found_as_no_release() {
        let info = parse_latest_body(r#"{"message":"Not Found"}"#, "0.1.0").unwrap();
        assert!(info.ok);
        assert!(!info.newer);
        assert!(info.remote.is_empty());
    }

    #[test]
    fn parse_latest_body_reads_tag() {
        let info = parse_latest_body(
            r#"{"tag_name":"v0.2.0","html_url":"https://github.com/Mr-Aurevo-X/LocalDock/releases/tag/v0.2.0"}"#,
            "0.1.0",
        )
        .unwrap();
        assert!(info.newer);
        assert_eq!(info.remote, "v0.2.0");
    }

    #[test]
    fn a_release_moved_to_the_new_owner_keeps_its_page() {
        let page = "https://github.com/MrAurevo/Hub-Dev/releases/tag/v9.0.0";
        let body = format!(r#"{{"tag_name":"v9.0.0","html_url":"{page}"}}"#);
        let info = parse_latest_body(&body, "0.1.0").unwrap();
        assert!(info.newer);
        assert_eq!(info.html_url, page);
        assert!(allowlisted_release_url(page).is_ok());
        let old_name = "https://github.com/MrAurevo/LocalDock/releases/tag/v9.0.0";
        assert!(allowlisted_release_url(old_name).is_ok());
        assert!(allowlisted_release_url(RELEASES_PAGE).is_ok());
        assert!(allowlisted_release_url(REPO_PAGE).is_ok());
    }

    #[test]
    fn other_owners_hosts_and_repos_are_refused() {
        for bad in [
            "https://github.com/mraurevo-x/LocalDock/releases/tag/v9.0.0",
            "https://github.com/mr-aurevo/LocalDock/releases/tag/v9.0.0",
            "https://github.com/evil/MrAurevo/LocalDock/releases/tag/v9.0.0",
            "https://github.com.evil.example/MrAurevo/LocalDock/releases/tag/v9.0.0",
            "http://github.com/MrAurevo/LocalDock/releases/tag/v9.0.0",
            "https://github.com/MrAurevo/Hub-Dev-evil/releases/tag/v9.0.0",
            "https://github.com/MrAurevo/LocalDock-evil/releases/tag/v9.0.0",
            "https://github.com/MrAurevo/Other/releases/tag/v9.0.0",
            "https://github.com/MrAurevo/LocalDock/releases/../../../evil",
            "https://github.com/MrAurevo/LocalDock",
        ] {
            assert!(allowlisted_release_url(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn curl_follows_a_moved_repository_over_https_only() {
        let args = curl_args();
        assert!(args.iter().any(|arg| arg == "--location"));
        let at = args.iter().position(|arg| arg == "--proto-redir").unwrap();
        assert_eq!(args[at + 1], "=https");
    }
}
