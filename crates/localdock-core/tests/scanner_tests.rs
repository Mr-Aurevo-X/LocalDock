// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
use localdock_core::scanner::{scan_disks, ScanControl};
use localdock_core::{scan_root, ProposedApp};
use std::path::{Path, PathBuf};

fn fixtures_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scanner")
}

fn find_proposal<'a>(proposals: &'a [ProposedApp], name: &str) -> &'a ProposedApp {
    proposals
        .iter()
        .find(|p| p.name == name)
        .unwrap_or_else(|| panic!("missing proposal named {name:?}; got {proposals:?}"))
}

#[test]
fn scan_root_finds_vite_and_django_fixtures() {
    let root = fixtures_root();
    let proposals = scan_root(&root, 3).expect("scan should succeed");

    let vite = find_proposal(&proposals, "fixture-vite-app");
    assert_eq!(vite.command, "npm");
    assert_eq!(vite.args, vec!["run", "dev"]);
    assert_eq!(vite.preferred_port, Some(3001));
    assert!(vite.cwd.ends_with("vite-app"));

    let django = find_proposal(&proposals, "django-app");
    assert_eq!(django.command, "python");
    assert_eq!(
        django.args,
        vec!["manage.py", "runserver", "127.0.0.1:8000"]
    );
    assert_eq!(django.preferred_port, Some(8000));
}

#[test]
fn scan_root_skips_plain_node_and_ambiguous_python() {
    let root = fixtures_root();
    let proposals = scan_root(&root, 3).expect("scan should succeed");

    assert!(
        !proposals.iter().any(|p| p.name == "fixture-plain-node"),
        "package.json without dev script must not be proposed"
    );
    assert!(
        !proposals
            .iter()
            .any(|p| p.cwd.ends_with("python-ambiguous")),
        "ambiguous python layout must not be auto-proposed"
    );
}

#[test]
fn scan_root_reads_env_port_when_no_vite_config() {
    let root = fixtures_root();
    let proposals = scan_root(&root, 3).expect("scan should succeed");

    let env_app = find_proposal(&proposals, "fixture-env-port");
    assert_eq!(env_app.preferred_port, Some(4321));
}

#[test]
fn scan_root_skips_node_modules_tree() {
    let root = std::env::temp_dir().join(format!("ld-scan-skip-{}", uuid::Uuid::new_v4()));
    let hidden = root.join("node_modules").join("hidden-package");
    std::fs::create_dir_all(&hidden).unwrap();
    std::fs::write(
        hidden.join("package.json"),
        r#"{"name":"hidden","scripts":{"dev":"vite"}}"#,
    )
    .unwrap();

    let proposals = scan_root(&root, 3).expect("scan should succeed");
    assert!(
        proposals.is_empty(),
        "node_modules contents must be skipped: {proposals:?}"
    );

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn scan_root_finds_nested_project() {
    let root = fixtures_root().join("nested");
    let proposals = scan_root(&root, 4).expect("scan should succeed");

    let nested = find_proposal(&proposals, "nested-web");
    assert_eq!(nested.command, "npm");
    assert!(nested.cwd.ends_with(Path::new("apps").join("web")));
}

#[test]
fn scan_root_respects_max_depth() {
    let root = fixtures_root();
    let shallow = scan_root(&root, 0).expect("scan should succeed");
    assert!(
        shallow.is_empty(),
        "depth 0 should only inspect root dir, which has no markers"
    );

    let limited = scan_root(&root.join("nested"), 1).expect("scan should succeed");
    assert!(
        limited.is_empty(),
        "depth 1 should not reach nested/apps/web: {limited:?}"
    );
}

#[test]
fn scan_root_finds_dev_local_script_and_js_port() {
    let root = fixtures_root();
    let proposals = scan_root(&root, 3).expect("scan should succeed");

    let lounge = find_proposal(&proposals, "fixture-lounge");
    assert_eq!(lounge.command, "pnpm");
    assert_eq!(lounge.args, vec!["run", "dev:local"]);
    assert_eq!(lounge.preferred_port, Some(4180));
    assert!(lounge.cwd.ends_with("dev-local-app"));
}

#[test]
fn scan_root_returns_io_error_for_missing_root() {
    let missing = fixtures_root().join("does-not-exist");
    let err = scan_root(&missing, 1).unwrap_err();
    assert!(err.to_string().contains("io"));
}

/// Builds a throwaway project folder and returns what the scanner proposes for it.
fn scan_project(files: &[(&str, &str)]) -> Vec<ProposedApp> {
    let root = std::env::temp_dir().join(format!("ld-scan-kind-{}", uuid::Uuid::new_v4()));
    for (name, text) in files {
        let path = root.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let proposals = scan_root(&root, 0).expect("scan should succeed");
    let _ = std::fs::remove_dir_all(&root);
    proposals
}

fn assert_launch(files: &[(&str, &str)], launch: &str, port: Option<u16>) {
    let proposals = scan_project(files);
    assert_eq!(proposals.len(), 1, "{files:?}: {proposals:?}");
    let app = &proposals[0];
    assert_eq!(format!("{} {}", app.command, app.args.join(" ")), launch);
    assert_eq!(app.preferred_port, port, "{launch}");
}

#[test]
fn scan_recognises_every_kind_of_server() {
    assert_launch(
        &[(
            "main.py",
            "from fastapi import FastAPI\n\napi = FastAPI(title=\"x\")\n",
        )],
        "python -m uvicorn main:api --host 127.0.0.1 --port 8000",
        Some(8000),
    );
    assert_launch(
        &[("app.py", "from flask import Flask\napp = Flask(__name__)\n")],
        "python -m flask --app app.py run --host=127.0.0.1 --port=5000",
        Some(5000),
    );
    assert_launch(
        &[("app.py", "import streamlit as st\n")],
        "python -m streamlit run app.py --server.address=127.0.0.1 --server.headless=true",
        Some(8501),
    );
    assert_launch(
        &[
            ("artisan", "#!/usr/bin/env php\n"),
            ("package.json", r#"{"scripts":{"dev":"vite"}}"#),
        ],
        "php artisan serve --host=127.0.0.1 --port=8000",
        Some(8000),
    );
    assert_launch(
        &[
            ("bin/rails", "#!/usr/bin/env ruby\n"),
            (".env", "PORT=3100\n"),
        ],
        "ruby bin/rails server -b 127.0.0.1 -p 3100",
        Some(3100),
    );
    assert_launch(
        &[("Gemfile", "source 'x'\ngem 'rails', '~> 8'\n")],
        "bundle exec rails server -b 127.0.0.1 -p 3000",
        Some(3000),
    );
    assert_launch(
        &[(
            "compose.yaml",
            "services:\n  web:\n    ports:\n      - \"8081:80\"\n",
        )],
        "docker compose up",
        Some(8081),
    );
    assert_launch(
        &[("Makefile", "PORT := 1\ndev: deps\n\tserver --port 8088\n")],
        "make dev",
        Some(8088),
    );
    assert_launch(
        &[
            ("package.json", r#"{"scripts":{"start":"ng serve"}}"#),
            ("bun.lock", ""),
        ],
        "bun run start",
        Some(4200),
    );
}

#[test]
fn scan_uses_the_project_virtual_environment() {
    let python = if cfg!(windows) {
        r".venv\Scripts\python.exe"
    } else {
        ".venv/bin/python"
    };
    let proposals = scan_project(&[("manage.py", ""), (python, "")]);
    assert_eq!(proposals[0].command, python);
}

#[test]
fn one_broken_package_json_does_not_end_the_scan() {
    let root = std::env::temp_dir().join(format!("ld-scan-broken-{}", uuid::Uuid::new_v4()));
    for (name, text) in [
        ("a", "{ not json"),
        ("b", "\u{feff}{\"scripts\":{\"dev\":\"vite\"}}"),
    ] {
        std::fs::create_dir_all(root.join(name)).unwrap();
        std::fs::write(root.join(name).join("package.json"), text).unwrap();
    }
    let proposals = scan_root(&root, 1).expect("scan should succeed");
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(proposals.len(), 1);
    assert_eq!(proposals[0].preferred_port, Some(5173));
}

#[test]
fn disk_scan_skips_system_folders_and_can_be_stopped() {
    let root = std::env::temp_dir().join(format!("ld-scan-disk-{}", uuid::Uuid::new_v4()));
    for name in ["work", "AppData", ".hidden"] {
        std::fs::create_dir_all(root.join(name)).unwrap();
        std::fs::write(root.join(name).join("manage.py"), "").unwrap();
    }
    let control = ScanControl::default();
    let roots = [root.clone()];
    let proposals = scan_disks(&roots, &control);
    assert_eq!(proposals.len(), 1, "{proposals:?}");
    assert!(proposals[0].cwd.ends_with("work"));

    control
        .stop
        .store(true, std::sync::atomic::Ordering::SeqCst);
    assert!(scan_disks(&roots, &control).is_empty());
    let _ = std::fs::remove_dir_all(&root);
}
