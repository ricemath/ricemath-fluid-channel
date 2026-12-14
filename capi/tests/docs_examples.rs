//! Given docs/c-api.md, when its examples are compiled and run, then each output equals the text block after it.
//! The Quick start programs are complete. The function examples run inside `main` after the set-up block of `## Functions`.

#[cfg(test)]
mod tests {
    use core::fmt::Write as _;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    /// The text between `## <name>` and the next `## ` heading.
    fn section(page: &str, name: &str) -> String {
        let start = page.find(&format!("\n## {name}\n")).expect("section") + 1;
        let rest = &page[start + 3..];
        rest.split("\n## ").next().expect("body").to_owned()
    }

    /// Pairs of a fenced block with the language and the text block that follows it.
    fn pairs(text: &str, lang: &str) -> Vec<(String, String)> {
        let open = format!("```{lang}\n");
        let mut found = Vec::new();
        let mut rest = text;
        while let Some(i) = rest.find(&open) {
            let after = &rest[i + open.len()..];
            let end = after.find("\n```\n").expect("end of block") + 1;
            let code = after[..end].to_owned();
            let tail = &after[end + 4..];
            if let Some(t) = tail.strip_prefix("\n```text\n") {
                let e = t.find("\n```").expect("end of text block") + 1;
                found.push((code, t[..e].to_owned()));
            }
            rest = tail;
        }
        found
    }

    fn library() -> PathBuf {
        let lib = root().join("target/release/libricemath_fluid_channel_capi.a");
        if !lib.exists() {
            let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
            let status = Command::new(cargo)
                .args([
                    "build",
                    "--offline",
                    "--release",
                    "-p",
                    "ricemath-fluid-channel-capi",
                ])
                .current_dir(root())
                .status()
                .expect("cargo");
            assert!(status.success());
        }
        lib
    }

    fn run_c(name: &str, source: &str) -> String {
        let dir = root().join("target/docs-examples");
        fs::create_dir_all(&dir).expect("dir");
        let src = dir.join(format!("{name}.c"));
        let exe = dir.join(name);
        fs::write(&src, source).expect("write");
        let compiled = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-pedantic", "-I"])
            .arg(root().join("capi/include"))
            .arg(&src)
            .arg(library())
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .output()
            .expect("cc");
        assert!(
            compiled.status.success(),
            "{}",
            String::from_utf8_lossy(&compiled.stderr)
        );
        let run = Command::new(&exe).output().expect("run");
        String::from_utf8(run.stdout).expect("utf8")
    }

    #[test]
    fn quick_start_programs_print_the_text_after_them() {
        let page = fs::read_to_string(root().join("docs/c-api.md")).expect("page");
        let programs: Vec<_> = pairs(&section(&page, "Quick start"), "c")
            .into_iter()
            .filter(|(code, _)| code.contains("int main"))
            .collect();
        assert!(
            programs.len() >= 2,
            "Quick start needs a result program and an error program"
        );
        for (index, (code, expected)) in programs.iter().enumerate() {
            assert_eq!(&run_c(&format!("quick{index}"), code), expected);
        }
    }

    #[test]
    fn every_function_example_prints_the_text_after_it() {
        let page = fs::read_to_string(root().join("docs/c-api.md")).expect("page");
        let functions = section(&page, "Functions");
        let setup = functions
            .split("```c\n")
            .nth(1)
            .and_then(|s| s.split("\n```").next())
            .expect("set-up block")
            .to_owned();
        let mut examples = Vec::new();
        for part in functions.split("\n### ").skip(1) {
            let found = pairs(part, "c");
            assert_eq!(
                found.len(),
                1,
                "one example in {}",
                part.lines().next().unwrap_or("")
            );
            examples.push(found.into_iter().next().expect("pair"));
        }
        assert!(examples.len() >= 40, "only {} examples", examples.len());
        let mut program = format!("{setup}\nint main(void) {{\n");
        for (index, (code, _)) in examples.iter().enumerate() {
            let _ = writeln!(program, "printf(\"@@{index}\\n\");\n{{\n{code}}}");
        }
        program += "return 0;\n}\n";
        let output = run_c("functions", &program);
        let parts: Vec<_> = output.split("@@").skip(1).collect();
        assert_eq!(parts.len(), examples.len());
        for (index, (part, (_, expected))) in parts.iter().zip(&examples).enumerate() {
            let body = part.split_once('\n').expect("marker line").1;
            assert_eq!(body, expected, "example {index}");
        }
    }
}
