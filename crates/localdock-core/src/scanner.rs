// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
use crate::LocalDockError;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

const SKIP_DIRS: &[&str] = &[
    "node_modules",
    ".git",
    "dist",
    "target",
    "venv",
    ".venv",
    ".next",
    ".turbo",
    ".vercel",
    ".cache",
    "__pycache__",
    "site-packages",
    "vendor",
    "coverage",
];

/// Extra folders left out when whole disks are scanned.
const SKIP_SYSTEM_DIRS: &[&str] = &[
    "appdata",
    "application data",
    "local settings",
    "windows",
    "windows.old",
    "program files",
    "program files (x86)",
    "programdata",
    "system volume information",
    "recovery",
    "perflogs",
    "lost+found",
    "snap",
    "timeshift",
];

const DISK_MAX_DEPTH: u32 = 12;

const DEV_SCRIPT_PREFERRED: &[&str] = &["dev", "dev:local", "dev:local:all", "start:dev"];

/// Scripts proposed only when their command is a known dev server.
const SERVER_SCRIPTS: &[&str] = &["serve", "start", "preview", "storybook", "web"];

const SERVER_HINTS: &[&str] = &[
    "vite",
    "next",
    "nuxt",
    "remix",
    "astro",
    "webpack-dev-server",
    "webpack serve",
    "react-scripts start",
    "ng serve",
    "nest start",
    "http-server",
    "live-server",
    "storybook",
    "nodemon",
    "tsx watch",
    "expo",
    "docusaurus",
    "gatsby",
    "parcel",
];

const VITE_CONFIG_NAMES: &[&str] = &[
    "vite.config.js",
    "vite.config.ts",
    "vite.config.mjs",
    "vite.config.cjs",
];

const ENV_FILES: &[&str] = &[".env", ".env.local", ".env.development"];

const COMPOSE_FILES: &[&str] = &[
    "compose.yaml",
    "compose.yml",
    "docker-compose.yml",
    "docker-compose.yaml",
];

/// Databases and brokers: not what a browser should open first.
const BACKING_SERVICE_PORTS: &[u16] = &[
    1433, 1521, 3306, 5432, 5433, 5672, 6379, 9092, 9200, 11211, 27017,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposedApp {
    pub name: String,
    pub cwd: PathBuf,
    pub command: String,
    pub args: Vec<String>,
    pub preferred_port: Option<u16>,
}

/// Progress and cancellation of a running scan, shared with the UI.
#[derive(Debug, Default)]
pub struct ScanControl {
    pub stop: AtomicBool,
    pub folders: AtomicUsize,
    pub found: AtomicUsize,
}

impl ScanControl {
    pub fn reset(&self) {
        self.stop.store(false, Ordering::SeqCst);
        self.folders.store(0, Ordering::SeqCst);
        self.found.store(0, Ordering::SeqCst);
    }
}

pub fn scan_root(root: &Path, max_depth: u32) -> Result<Vec<ProposedApp>, LocalDockError> {
    // An unreadable root is an error; an unreadable folder further down is only skipped.
    std::fs::read_dir(root)?;
    let mut proposals = Vec::new();
    scan_dir(
        root,
        0,
        max_depth,
        false,
        &ScanControl::default(),
        &mut proposals,
    );
    Ok(proposals)
}

/// Scan whole disks. Only projects with a known port are kept, system folders are skipped.
pub fn scan_disks(roots: &[PathBuf], control: &ScanControl) -> Vec<ProposedApp> {
    let mut proposals = Vec::new();
    for root in roots {
        scan_dir(root, 0, DISK_MAX_DEPTH, true, control, &mut proposals);
    }
    proposals
}

#[cfg(windows)]
pub fn disk_roots() -> Vec<PathBuf> {
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
    const DRIVE_FIXED: u32 = 3;

    let mask = unsafe { GetLogicalDrives() };
    (0..26u8)
        .filter(|bit| mask & (1 << bit) != 0)
        .map(|bit| format!("{}:\\", (b'A' + bit) as char))
        .filter(|root| {
            let wide: Vec<u16> = root.encode_utf16().chain(std::iter::once(0)).collect();
            unsafe { GetDriveTypeW(wide.as_ptr()) == DRIVE_FIXED }
        })
        .map(PathBuf::from)
        .collect()
}

#[cfg(not(windows))]
pub fn disk_roots() -> Vec<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .into_iter()
        .chain(["/opt", "/srv", "/mnt", "/media", "/run/media"].map(PathBuf::from))
        .filter(|root| root.is_dir())
        .collect()
}

fn scan_dir(
    dir: &Path,
    depth: u32,
    max_depth: u32,
    whole_disk: bool,
    control: &ScanControl,
    proposals: &mut Vec<ProposedApp>,
) {
    if control.stop.load(Ordering::Relaxed) {
        return;
    }
    control.folders.fetch_add(1, Ordering::Relaxed);

    if let Some(proposal) = detect_in_dir(dir) {
        if !whole_disk || proposal.preferred_port.is_some() {
            proposals.push(proposal);
            control.found.fetch_add(1, Ordering::Relaxed);
        }
    }

    if depth >= max_depth {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        // Links and junctions are not followed: file_type() does not report them as folders.
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if SKIP_DIRS.iter().any(|skip| name == *skip) || (whole_disk && is_system_dir(&name)) {
            continue;
        }
        scan_dir(
            &entry.path(),
            depth + 1,
            max_depth,
            whole_disk,
            control,
            proposals,
        );
    }
}

fn is_system_dir(name: &str) -> bool {
    name.starts_with('.')
        || name.starts_with('$')
        || SKIP_SYSTEM_DIRS.contains(&name.to_ascii_lowercase().as_str())
}

fn detect_in_dir(dir: &Path) -> Option<ProposedApp> {
    detect_django(dir)
        .or_else(|| detect_laravel(dir))
        .or_else(|| detect_rails(dir))
        .or_else(|| detect_npm_dev(dir))
        .or_else(|| detect_python(dir))
        .or_else(|| detect_compose(dir))
        .or_else(|| detect_make(dir))
}

fn proposal(dir: &Path, command: String, args: &[&str], port: Option<u16>) -> ProposedApp {
    ProposedApp {
        name: dir_name(dir),
        cwd: dir.to_path_buf(),
        command,
        args: args.iter().map(|arg| (*arg).to_string()).collect(),
        preferred_port: port,
    }
}

/// The project's own virtual environment when it has one. The path stays relative to the
/// project: registered commands may not contain spaces, folders often do.
fn python_command(dir: &Path) -> String {
    let candidates: &[&str] = if cfg!(windows) {
        &[r".venv\Scripts\python.exe", r"venv\Scripts\python.exe"]
    } else {
        &[".venv/bin/python", "venv/bin/python"]
    };
    candidates
        .iter()
        .find(|rel| dir.join(rel).is_file())
        .map_or_else(|| "python".into(), |rel| (*rel).to_string())
}

fn detect_django(dir: &Path) -> Option<ProposedApp> {
    if !dir.join("manage.py").is_file() {
        return None;
    }
    let args = ["manage.py", "runserver", "127.0.0.1:8000"];
    Some(proposal(dir, python_command(dir), &args, Some(8000)))
}

fn detect_laravel(dir: &Path) -> Option<ProposedApp> {
    if !dir.join("artisan").is_file() {
        return None;
    }
    let args = ["artisan", "serve", "--host=127.0.0.1", "--port=8000"];
    Some(proposal(dir, "php".into(), &args, Some(8000)))
}

fn detect_rails(dir: &Path) -> Option<ProposedApp> {
    let has_bin = dir.join("bin").join("rails").is_file();
    let in_gemfile = || {
        read_text(&dir.join("Gemfile")).is_some_and(|text| {
            text.lines().any(|line| {
                let line = line.trim();
                line.starts_with("gem \"rails\"") || line.starts_with("gem 'rails'")
            })
        })
    };
    if !has_bin && !in_gemfile() {
        return None;
    }
    let port = guess_env_port(dir).unwrap_or(3000);
    let port_text = port.to_string();
    let server = ["server", "-b", "127.0.0.1", "-p", port_text.as_str()];
    // bin/rails is a Ruby script: Windows cannot run it without naming the interpreter.
    let (command, prefix): (&str, &[&str]) = if has_bin {
        ("ruby", &["bin/rails"])
    } else {
        ("bundle", &["exec", "rails"])
    };
    let args: Vec<&str> = prefix.iter().chain(server.iter()).copied().collect();
    Some(proposal(dir, command.into(), &args, Some(port)))
}

fn detect_python(dir: &Path) -> Option<ProposedApp> {
    for file in ["app.py", "main.py", "wsgi.py"] {
        let Some(text) = read_text(&dir.join(file)) else {
            continue;
        };
        let imports = |module: &str| {
            text.lines().any(|line| {
                let mut words = line.split(|c: char| c.is_whitespace() || c == '.' || c == ',');
                matches!(words.next(), Some("import" | "from")) && words.next() == Some(module)
            })
        };
        let command = python_command(dir);
        if imports("fastapi") {
            let target = format!(
                "{}:{}",
                file.trim_end_matches(".py"),
                fastapi_variable(&text).unwrap_or("app")
            );
            let args = [
                "-m",
                "uvicorn",
                target.as_str(),
                "--host",
                "127.0.0.1",
                "--port",
                "8000",
            ];
            return Some(proposal(dir, command, &args, Some(8000)));
        }
        if imports("flask") {
            let args = [
                "-m",
                "flask",
                "--app",
                file,
                "run",
                "--host=127.0.0.1",
                "--port=5000",
            ];
            return Some(proposal(dir, command, &args, Some(5000)));
        }
        if imports("streamlit") {
            let args = [
                "-m",
                "streamlit",
                "run",
                file,
                "--server.address=127.0.0.1",
                "--server.headless=true",
            ];
            return Some(proposal(dir, command, &args, Some(8501)));
        }
    }
    None
}

/// `api = FastAPI(...)` -> `api`
fn fastapi_variable(text: &str) -> Option<&str> {
    text.lines().find_map(|line| {
        let (left, right) = line.split_once('=')?;
        if !right.trim_start().starts_with("FastAPI(") || line.starts_with(char::is_whitespace) {
            return None;
        }
        let name = left.split(':').next()?.trim();
        (!name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
            .then_some(name)
    })
}

fn detect_compose(dir: &Path) -> Option<ProposedApp> {
    let port = COMPOSE_FILES
        .iter()
        .filter_map(|name| read_text(&dir.join(name)))
        .find_map(|text| compose_port(&text))?;
    Some(proposal(
        dir,
        "docker".into(),
        &["compose", "up"],
        Some(port),
    ))
}

/// First published host port, a web-looking one before a database one.
fn compose_port(text: &str) -> Option<u16> {
    let mut section: Option<usize> = None;
    let mut ports = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if trimmed == "ports:" {
            section = Some(indent);
            continue;
        }
        let Some(base) = section else { continue };
        if indent < base || (indent == base && !trimmed.starts_with('-')) {
            section = None;
            continue;
        }
        let item = trimmed.trim_start_matches('-').trim();
        if let Some(value) = item.strip_prefix("published:") {
            ports.extend(parse_first_port(value.trim().trim_matches(['"', '\''])));
        } else if trimmed.starts_with('-') {
            ports.extend(compose_short_port(item));
        }
    }
    ports
        .iter()
        .find(|port| !BACKING_SERVICE_PORTS.contains(port))
        .or(ports.first())
        .copied()
}

/// `"127.0.0.1:8080:80/tcp"`, `8080:80`, `${PORT:-8080}:80` -> 8080
fn compose_short_port(item: &str) -> Option<u16> {
    let value = item.split(" #").next()?.trim().trim_matches(['"', '\'']);
    if let Some((_, rest)) = value.split_once(":-") {
        return parse_first_port(rest);
    }
    let mut parts = value.rsplit(':');
    let _container = parts.next()?;
    parts.next().and_then(parse_first_port)
}

fn detect_make(dir: &Path) -> Option<ProposedApp> {
    let text = read_text(&dir.join("Makefile"))?;
    let target = ["dev", "serve", "start"].into_iter().find(|target| {
        text.lines().any(|line| {
            line.strip_prefix(target)
                .map(str::trim_start)
                .and_then(|rest| rest.strip_prefix(':'))
                .is_some_and(|rest| !rest.starts_with('='))
        })
    })?;
    let port = guess_env_port(dir).or_else(|| parse_port_from_command(&text))?;
    Some(proposal(dir, "make".into(), &[target], Some(port)))
}

fn read_text(path: &Path) -> Option<String> {
    if !path.is_file() {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    Some(text.trim_start_matches('\u{feff}').to_string())
}

fn detect_npm_dev(dir: &Path) -> Option<ProposedApp> {
    // A package.json that cannot be parsed belongs to one project: it must not end the scan.
    let json: Value = serde_json::from_str(&read_text(&dir.join("package.json"))?).ok()?;
    let scripts = json.get("scripts").and_then(Value::as_object)?;
    let script_name = pick_dev_script(scripts)?;
    let script_body = scripts
        .get(&script_name)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    let name = json
        .get("name")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| dir_name(dir));

    let preferred_port = guess_vite_port(dir)
        .or_else(|| guess_env_port(dir))
        .or_else(|| parse_port_from_command(&script_body))
        .or_else(|| guess_port_from_script_file(dir, &script_body))
        .or_else(|| framework_default_port(&script_body));

    Some(ProposedApp {
        name,
        cwd: dir.to_path_buf(),
        command: package_runner(dir, &json),
        args: vec!["run".into(), script_name],
        preferred_port,
    })
}

fn framework_default_port(script: &str) -> Option<u16> {
    let script = script.to_ascii_lowercase();
    let runs = |tool: &str| {
        script
            .split(|c: char| c.is_whitespace() || c == '&' || c == ';')
            .any(|word| word == tool)
    };
    if script.contains("vite preview") {
        Some(4173)
    } else if script.contains("storybook") {
        Some(6006)
    } else if script.contains("ng serve") {
        Some(4200)
    } else if runs("vite") {
        Some(5173)
    } else if runs("astro") {
        Some(4321)
    } else if runs("next") || runs("nuxt") || script.contains("react-scripts start") {
        Some(3000)
    } else {
        None
    }
}

fn pick_dev_script(scripts: &serde_json::Map<String, Value>) -> Option<String> {
    for key in DEV_SCRIPT_PREFERRED {
        if script_is_runnable(scripts.get(*key)) {
            return Some((*key).to_string());
        }
    }

    let mut extras: Vec<String> = scripts
        .iter()
        .filter(|(key, value)| key.starts_with("dev:") && script_is_runnable(Some(value)))
        .map(|(key, _)| key.clone())
        .collect();
    extras.sort();
    extras.into_iter().next().or_else(|| {
        SERVER_SCRIPTS
            .iter()
            .find(|key| {
                scripts
                    .get(**key)
                    .and_then(Value::as_str)
                    .is_some_and(is_server_script)
            })
            .map(|key| (*key).to_string())
    })
}

fn is_server_script(script: &str) -> bool {
    let script = script.to_ascii_lowercase();
    !script.contains("eslint") && SERVER_HINTS.iter().any(|hint| script.contains(hint))
}

fn script_is_runnable(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_str)
        .is_some_and(|script| !script.trim().is_empty())
}

fn package_runner(dir: &Path, json: &Value) -> String {
    let package_manager = json
        .get("packageManager")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    if package_manager.starts_with("bun")
        || dir.join("bun.lockb").is_file()
        || dir.join("bun.lock").is_file()
    {
        return "bun".into();
    }
    if package_manager.starts_with("pnpm")
        || dir.join("pnpm-lock.yaml").is_file()
        || dir.join("pnpm-workspace.yaml").is_file()
    {
        return "pnpm".into();
    }
    if package_manager.starts_with("yarn") || dir.join("yarn.lock").is_file() {
        return "yarn".into();
    }
    "npm".into()
}

fn guess_vite_port(dir: &Path) -> Option<u16> {
    for name in VITE_CONFIG_NAMES {
        let path = dir.join(name);
        if !path.is_file() {
            continue;
        }
        let content = std::fs::read_to_string(&path).ok()?;
        if let Some(port) = parse_port_from_vite_config(&content) {
            return Some(port);
        }
    }
    None
}

fn parse_port_from_vite_config(content: &str) -> Option<u16> {
    for line in content.lines() {
        let Some(port_idx) = line.find("port:") else {
            continue;
        };
        let after = &line[port_idx + 5..];
        let digits: String = after
            .chars()
            .skip_while(|c| c.is_whitespace())
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if let Ok(port) = digits.parse::<u16>() {
            if port > 0 {
                return Some(port);
            }
        }
    }
    None
}

fn parse_port_from_command(cmd: &str) -> Option<u16> {
    for marker in ["--port=", "--port "] {
        if let Some(idx) = cmd.find(marker) {
            if let Some(port) = parse_first_port(&cmd[idx + marker.len()..]) {
                return Some(port);
            }
        }
    }
    None
}

fn guess_port_from_script_file(dir: &Path, cmd: &str) -> Option<u16> {
    for token in cmd.split_whitespace() {
        let token = token.trim_matches(|c| c == '"' || c == '\'');
        let lower = token.to_ascii_lowercase();
        if !(lower.ends_with(".mjs")
            || lower.ends_with(".js")
            || lower.ends_with(".cjs")
            || lower.ends_with(".ts"))
        {
            continue;
        }
        let path = dir.join(token);
        let Ok(content) = std::fs::read_to_string(&path) else {
            continue;
        };
        if let Some(port) = parse_port_from_js(&content) {
            return Some(port);
        }
    }
    None
}

fn parse_port_from_js(content: &str) -> Option<u16> {
    for needle in ["PORT || ", "PORT||", "PORT ?? ", "PORT??"] {
        let mut rest = content;
        while let Some(idx) = rest.find(needle) {
            if let Some(port) = parse_first_port(&rest[idx + needle.len()..]) {
                return Some(port);
            }
            rest = &rest[idx + needle.len()..];
        }
    }
    None
}

fn parse_first_port(after: &str) -> Option<u16> {
    let digits: String = after
        .chars()
        .skip_while(|c| c.is_whitespace())
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse::<u16>().ok().filter(|port| *port > 0)
}

fn guess_env_port(dir: &Path) -> Option<u16> {
    ENV_FILES
        .iter()
        .filter_map(|name| read_text(&dir.join(name)))
        .find_map(|text| {
            text.lines().find_map(|line| {
                let value = line.trim().strip_prefix("PORT=")?;
                let value = value.trim().trim_matches(['"', '\'']);
                value.parse::<u16>().ok().filter(|port| *port > 0)
            })
        })
}

fn dir_name(dir: &Path) -> String {
    dir.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "app".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ld-scan-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn parse_vite_port_from_config_line() {
        let content = "export default {\n  server: { port: 4173 },\n}\n";
        assert_eq!(parse_port_from_vite_config(content), Some(4173));
    }

    #[test]
    fn parse_port_from_js_reads_env_fallback() {
        let content = "const port = Number(process.env.PORT || 4180)\n";
        assert_eq!(parse_port_from_js(content), Some(4180));
    }

    #[test]
    fn parse_port_from_command_reads_flag() {
        assert_eq!(
            parse_port_from_command("next dev --port 3005 --hostname 127.0.0.1"),
            Some(3005)
        );
    }

    #[test]
    fn pick_dev_prefers_dev_over_dev_local() {
        let scripts = serde_json::json!({
            "dev": "vite",
            "dev:local": "node server.mjs"
        })
        .as_object()
        .cloned()
        .unwrap();
        assert_eq!(pick_dev_script(&scripts).as_deref(), Some("dev"));
    }

    #[test]
    fn pick_dev_uses_dev_local_when_no_dev() {
        let scripts = serde_json::json!({
            "build": "vite build",
            "dev:local": "node scripts/dev-local.mjs",
            "dev:incremental": "pnpm --filter incremental-x run dev"
        })
        .as_object()
        .cloned()
        .unwrap();
        assert_eq!(pick_dev_script(&scripts).as_deref(), Some("dev:local"));
    }

    #[test]
    fn guess_env_port_reads_dotenv() {
        let dir = temp_dir();
        fs::write(dir.join(".env"), "PORT=9001\n").unwrap();
        assert_eq!(guess_env_port(&dir), Some(9001));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn compose_prefers_web_port_over_database() {
        let text = "services:\n  db:\n    ports:\n      - \"5432:5432\"\n  web:\n    ports:\n      - 127.0.0.1:8080:80/tcp\n    volumes:\n      - 9999:/x\n";
        assert_eq!(compose_port(text), Some(8080));
        assert_eq!(
            compose_port("a:\n  ports:\n  - \"${WEB:-8090}:80\"\n"),
            Some(8090)
        );
        assert_eq!(
            compose_port("a:\n  ports:\n    - target: 80\n      published: \"8443\"\n"),
            Some(8443)
        );
        assert_eq!(compose_port("a:\n  ports:\n    - \"80\"\n"), None);
    }

    #[test]
    fn plain_start_script_is_not_a_server() {
        assert!(!is_server_script("node index.js"));
        assert!(is_server_script("react-scripts start"));
    }

    #[test]
    fn system_folders_are_skipped_on_whole_disks() {
        for name in ["Windows", "AppData", "$Recycle.Bin", ".cargo"] {
            assert!(is_system_dir(name), "{name}");
        }
        assert!(!is_system_dir("Projects"));
    }

    #[test]
    fn skips_listed_directories() {
        assert!(SKIP_DIRS.contains(&"node_modules"));
    }
}
