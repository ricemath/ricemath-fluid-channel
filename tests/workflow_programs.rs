//! Checks the release workflows: each `$LIB_` name that is used is defined, and each job
//! that calls `cpanm`, `pytest`, `javac`, `java` or `mvn` installs what it needs first.
//! The crate file has no `.github/`: then the test prints a message and passes.

use std::fs;
use std::path::PathBuf;

/// Splits a workflow into (job name, job text) pairs.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_name = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim_start().starts_with('#');
        if is_name {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

/// Names used as `$LIB_X`, `${LIB_X}` or `env.LIB_X` in the text.
fn lib_uses(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let b = text.as_bytes();
    let mut i = 0;
    while let Some(p) = text[i..].find("LIB_") {
        let start = i + p;
        let mut end = start;
        while end < b.len()
            && (b[end].is_ascii_uppercase() || b[end].is_ascii_digit() || b[end] == b'_')
        {
            end += 1;
        }
        let before = &text[..start];
        if before.ends_with('$')
            || before.ends_with("${")
            || before.ends_with("env.")
            || before.ends_with("-e ")
        {
            out.push(text[start..end].to_string());
        }
        i = end.max(start + 4);
    }
    out
}

/// Names defined in the top `env:` block (two-space indent, before `jobs:`), or in a job.
fn lib_defs(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| {
            let t = l.trim_start();
            let name = t.split(':').next()?;
            (t.starts_with("LIB_") && t.contains(':')).then(|| name.to_string())
        })
        .collect()
}

/// First line index of a line that runs `word` as a program, or None.
fn first_call(text: &str, word: &str) -> Option<usize> {
    text.lines().position(|l| {
        let t = l.trim_start();
        if t.starts_with('#') || t.starts_with("- name:") {
            return false;
        }
        let starts = [
            format!("{word} "),
            format!("&& {word} "),
            format!("; {word} "),
            format!("do {word} "),
            format!("$({word} "),
            format!("then {word} "),
        ];
        let t = t.trim_start_matches("run: ").trim_start_matches("- run: ");
        starts
            .iter()
            .any(|p| t.starts_with(p.as_str()) || t.contains(&format!(" {p}")))
            && !t.contains(&format!("pip install {word}"))
            && !t.contains(&format!("install -y {word}"))
    })
}

fn workflow_files() -> Option<Vec<(String, String)>> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(".github")
        .join("workflows");
    if !dir.exists() {
        eprintln!("skipped: {} is not in the package", dir.display());
        return None;
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
    {
        let path = entry.expect("directory entry").path();
        if path.extension().is_some_and(|e| e == "yml") {
            let text = fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
            files.push((
                path.file_name().unwrap().to_string_lossy().into_owned(),
                text,
            ));
        }
    }
    assert!(!files.is_empty(), "no workflow file");
    Some(files)
}

/// Problems of one workflow text, as messages.
fn problems(name: &str, text: &str) -> Vec<String> {
    let mut bad = Vec::new();
    let defs = lib_defs(text);
    for u in lib_uses(text) {
        if !defs.contains(&u) {
            bad.push(format!("{name}: {u} is used and not defined"));
        }
    }
    for (job, body) in jobs(text) {
        if let Some(c) = first_call(&body, "cpanm") {
            let lines: Vec<&str> = body.lines().collect();
            let before = lines[..c].join("\n");
            let ok = before.contains("install -y cpanminus")
                && before.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\"");
            if !ok {
                bad.push(format!(
                    "{name}: job {job} calls cpanm without an earlier install with PERL5LIB"
                ));
            }
        }
        if let Some(c) = first_call(&body, "pytest") {
            let lines: Vec<&str> = body.lines().collect();
            let before = lines[..=c].join("\n");
            if !before.contains("install") || !before.contains("pytest") {
                bad.push(format!(
                    "{name}: job {job} runs pytest without an earlier install"
                ));
            }
        }
        let uses_java = ["javac", "java", "mvn"]
            .iter()
            .any(|w| first_call(&body, w).is_some());
        if uses_java && !body.contains("actions/setup-java@") {
            bad.push(format!(
                "{name}: job {job} uses java, javac or mvn without the setup-java step"
            ));
        }
    }
    bad
}

#[test]
fn release_workflows_define_and_install_what_they_use() {
    let Some(files) = workflow_files() else {
        return;
    };
    let bad: Vec<String> = files.iter().flat_map(|(n, t)| problems(n, t)).collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn undefined_lib_name_is_named() {
    let text = "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    let bad = problems("t.yml", text);
    assert_eq!(
        bad,
        vec!["t.yml: LIB_B is used and not defined".to_string()]
    );
}

#[test]
fn cpanm_without_install_and_java_without_setup_fail() {
    let text = "jobs:\n  j:\n    steps:\n      - run: cpanm --notest X\n      - run: mvn package\n";
    let bad = problems("t.yml", text);
    assert_eq!(bad.len(), 2, "{bad:?}");
}
