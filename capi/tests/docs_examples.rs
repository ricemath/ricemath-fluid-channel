//! Given docs/c-api.md, when its examples are compiled and run, then each output equals the text block after it.
//! The Quick start programs are complete. The function examples run inside `main` after the set-up block of `## Functions`.

#[path = "tool_present/mod.rs"]
mod tool_present;

#[cfg(all(test, unix, not(target_env = "musl")))]
mod tests {
    use super::tool_present::tool_present;
    use core::fmt::Write as _;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    type TestResult = Result<(), Box<dyn core::error::Error>>;

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    /// The text between `## <name>` and the next `## ` heading.
    fn section(page: &str, name: &str) -> Result<String, String> {
        let start = page.find(&format!("\n## {name}\n")).ok_or("section")? + 1;
        let rest = &page[start + 3..];
        Ok(rest.split("\n## ").next().unwrap_or_default().to_owned())
    }

    /// Pairs of a fenced block with the language and the text block that follows it.
    fn pairs(text: &str, lang: &str) -> Result<Vec<(String, String)>, String> {
        let open = format!("```{lang}\n");
        let mut found = Vec::new();
        let mut rest = text;
        while let Some(i) = rest.find(&open) {
            let after = &rest[i + open.len()..];
            let end = after.find("\n```\n").ok_or("end of block")? + 1;
            let code = after[..end].to_owned();
            let tail = &after[end + 4..];
            if let Some(t) = tail.strip_prefix("\n```text\n") {
                let e = t.find("\n```").ok_or("end of text block")? + 1;
                found.push((code, t[..e].to_owned()));
            }
            rest = tail;
        }
        Ok(found)
    }

    fn library() -> Result<PathBuf, Box<dyn core::error::Error>> {
        // The folder of this build: CARGO_TARGET_DIR when it is set (the Alpine and emulated jobs use one).
        let target = match std::env::var_os("CARGO_TARGET_DIR") {
            Some(dir) => root().join(dir),
            None => root().join("target"),
        };
        let lib = target.join("release/libricemath_fluid_channel_capi.a");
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
                .status()?;
            assert!(status.success());
        }
        Ok(lib)
    }

    fn run_c(name: &str, source: &str) -> Result<String, Box<dyn core::error::Error>> {
        let target = match std::env::var_os("CARGO_TARGET_DIR") {
            Some(dir) => root().join(dir),
            None => root().join("target"),
        };
        let dir = target.join("docs-examples");
        fs::create_dir_all(&dir)?;
        let src = dir.join(format!("{name}.c"));
        let exe = dir.join(name);
        fs::write(&src, source)?;
        let compiled = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-pedantic", "-I"])
            .arg(root().join("capi/include"))
            .arg(&src)
            .arg(library()?)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .output()?;
        assert!(
            compiled.status.success(),
            "{}",
            String::from_utf8_lossy(&compiled.stderr)
        );
        let run = Command::new(&exe).output()?;
        Ok(String::from_utf8(run.stdout)?)
    }

    #[test]
    fn quick_start_programs_print_the_text_after_them() -> TestResult {
        if !tool_present("cc", "--version") {
            return Ok(());
        }
        let page = fs::read_to_string(root().join("docs/c-api.md"))?;
        let programs: Vec<_> = pairs(&section(&page, "Quick start")?, "c")?
            .into_iter()
            .filter(|(code, _)| code.contains("int main"))
            .collect();
        assert!(
            programs.len() >= 2,
            "Quick start needs a result program and an error program"
        );
        for (index, (code, expected)) in programs.iter().enumerate() {
            assert_eq!(&run_c(&format!("quick{index}"), code)?, expected);
        }
        Ok(())
    }

    #[test]
    fn every_function_example_prints_the_text_after_it() -> TestResult {
        if !tool_present("cc", "--version") {
            return Ok(());
        }
        let page = fs::read_to_string(root().join("docs/c-api.md"))?;
        let functions = section(&page, "Functions")?;
        let setup = functions
            .split("```c\n")
            .nth(1)
            .and_then(|s| s.split("\n```").next())
            .ok_or("set-up block")?
            .to_owned();
        let mut examples = Vec::new();
        for part in functions.split("\n### ").skip(1) {
            let found = pairs(part, "c")?;
            assert_eq!(
                found.len(),
                1,
                "one example in {}",
                part.lines().next().unwrap_or_default()
            );
            examples.push(found.into_iter().next().ok_or("pair")?);
        }
        assert!(examples.len() >= 40, "only {} examples", examples.len());
        let mut program = format!("{setup}\nint main(void) {{\n");
        for (index, (code, _)) in examples.iter().enumerate() {
            let _ = writeln!(program, "printf(\"@@{index}\\n\");\n{{\n{code}}}");
        }
        program += "return 0;\n}\n";
        let output = run_c("functions", &program)?;
        let parts: Vec<_> = output.split("@@").skip(1).collect();
        assert_eq!(parts.len(), examples.len());
        for (index, (part, (_, expected))) in parts.iter().zip(&examples).enumerate() {
            let body = part.split_once('\n').ok_or("marker line")?.1;
            assert_eq!(body, expected, "example {index}");
        }
        Ok(())
    }

    #[test]
    fn uncertainty_section_examples_print_the_text_after_them() -> TestResult {
        if !tool_present("cc", "--version") {
            return Ok(());
        }
        let page = fs::read_to_string(root().join("docs/c-api.md"))?;
        let text = section(&page, "Numbers with an uncertainty")?;
        let programs = pairs(&text, "c")?;
        assert_eq!(
            programs.len(),
            2,
            "a measured example and a propagate example"
        );
        for (index, (code, expected)) in programs.iter().enumerate() {
            assert_eq!(&run_c(&format!("uncertain{index}"), code)?, expected);
        }
        let (first, _) = &programs[0];
        assert!(first.contains("out->note") && first.contains("rm_fluidchannel_note_text"));
        // The propagate form is last; the plain portion comes first.
        let propagate = text
            .find("### The lower-level form")
            .ok_or("lower-level form")?;
        assert!(text.find("### Units").ok_or("units")? < propagate);
        assert!(text.find("### Valid warnings").ok_or("warnings")? < propagate);
        let plain_end = page.find("\n## Help\n").ok_or("plain portion")?;
        assert!(
            plain_end
                < page
                    .find("\n## Numbers with an uncertainty\n")
                    .ok_or("section")?
        );
        Ok(())
    }
}
