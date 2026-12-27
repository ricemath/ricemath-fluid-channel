//! Offline contracts for shipping the optional C uncertainty header.
//!
//! Given the two public headers, the built library and the release workflow, when they are compared and
//! an extracted-style distribution is compiled against, then both headers ship, every measured entry
//! point is declared and exported, the plain header is unchanged, and the binding inventories read only
//! the plain header.

#[path = "tool_present/mod.rs"]
mod tool_present;

#[cfg(test)]
mod tests {
    use crate::tool_present::tool_present;
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    const PLAIN: &str = "capi/include/ricemath_fluidchannel.h";
    const EXPANSION: &str = "capi/include/ricemath_fluidchannel_expansion.h";
    const UNCERTAIN: &str = "capi/include/ricemath_fluid_channel_uncertain.h";

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn read(relative: &str) -> String {
        fs::read_to_string(root().join(relative)).expect("read file")
    }

    /// The `rm_fluidchannel_*` function names that a header declares.
    fn declared(header: &str) -> BTreeSet<String> {
        header
            .lines()
            .filter_map(|line| {
                let rest = line
                    .strip_prefix("int32_t ")
                    .or_else(|| line.strip_prefix("const char *"))?;
                let name = rest.split('(').next()?;
                name.starts_with("rm_fluidchannel_")
                    .then(|| name.to_owned())
            })
            .collect()
    }

    /// The `rm_fluidchannel_*` names that an `nm` listing prints.
    /// On macOS every C symbol has one leading underscore, so one is taken off first.
    fn exported_names(listing: &str, apple: bool) -> BTreeSet<String> {
        listing
            .lines()
            .filter_map(|line| line.split_whitespace().last())
            .map(|name| {
                let name = if apple {
                    name.strip_prefix('_').unwrap_or(name)
                } else {
                    name
                };
                name.to_owned()
            })
            .filter(|name| name.starts_with("rm_fluidchannel_"))
            .collect()
    }

    /// The static library in the target folder of this build (`CARGO_TARGET_DIR` when set); built when absent.
    fn library() -> PathBuf {
        let target = target_dir();
        let lib = target.join("release/libricemath_fluid_channel_capi.a");
        if !lib.exists() {
            let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
            let status = Command::new(cargo)
                .args([
                    "build",
                    "--release",
                    "--locked",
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

    fn target_dir() -> PathBuf {
        match std::env::var_os("CARGO_TARGET_DIR") {
            Some(dir) => root().join(dir),
            None => root().join("target"),
        }
    }

    #[test]
    fn release_workflow_stages_and_checks_both_headers() {
        let flow = read(".github/workflows/c-release.yml");
        assert!(flow.contains("LIB_HEADER_UNCERTAIN: ricemath_fluid_channel_uncertain.h"));
        assert!(flow.contains("capi/include/\"$LIB_HEADER_UNCERTAIN\" \"$package/include/\""));
        assert!(flow.contains("capi/include/\"$LIB_HEADER_EXPANSION\""));
        assert!(flow.contains("grep -q \"include/$LIB_HEADER\" listing.txt"));
        assert!(flow.contains("grep -q \"include/$LIB_HEADER_UNCERTAIN\" listing.txt"));
        assert!(flow.contains("capi/tests/measured.c \"$PACKAGE/lib/$STATIC\""));
    }

    #[test]
    #[cfg(all(unix, not(target_env = "musl")))]
    fn distribution_with_both_headers_links_measured_and_propagate_calls() {
        let dist = target_dir().join("c-release-uncertain/dist");
        let include = dist.join("include");
        let lib_dir = dist.join("lib");
        fs::create_dir_all(&include).expect("include dir");
        fs::create_dir_all(&lib_dir).expect("lib dir");
        for header in [PLAIN, EXPANSION, UNCERTAIN] {
            let name = Path::new(header).file_name().expect("name");
            fs::copy(root().join(header), include.join(name)).expect("copy header");
        }
        fs::copy(library(), lib_dir.join("libricemath_fluid_channel_capi.a"))
            .expect("copy library");
        let page = read("docs/c-api.md");
        let section = page
            .split("\n## Numbers with an uncertainty\n")
            .nth(1)
            .and_then(|rest| rest.split("\n## ").next())
            .expect("section");
        let programs: Vec<&str> = section
            .split("```c\n")
            .skip(1)
            .filter_map(|part| part.split("\n```").next())
            .collect();
        assert_eq!(programs.len(), 2);
        // A plain-only program needs only the plain header and the same include path.
        let plain_only = "#include \"ricemath_fluidchannel.h\"\nint main(void) { double v = 0.0; return (int)rm_fluidchannel_rectangular_weir_discharge(2.0, 0.3, 0.6, 9.81, &v, 0) != 0; }\n";
        let mut sources: Vec<String> = programs.iter().map(|code| format!("{code}\n")).collect();
        sources.push(plain_only.to_owned());
        if !tool_present("cc", "--version") {
            return;
        }
        for (index, source) in sources.iter().enumerate() {
            let src = dist.join(format!("example{index}.c"));
            let exe = dist.join(format!("example{index}"));
            fs::write(&src, source).expect("write source");
            let compiled = Command::new("cc")
                .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
                .arg(&include)
                .arg(&src)
                .arg(lib_dir.join("libricemath_fluid_channel_capi.a"))
                .args(["-ldl", "-lpthread", "-lm", "-o"])
                .arg(&exe)
                .output()
                .expect("cc");
            assert!(
                compiled.status.success(),
                "example {index}: {}",
                String::from_utf8_lossy(&compiled.stderr)
            );
            let run = Command::new(&exe).output().expect("run");
            assert!(run.status.success(), "example {index} exits zero");
        }
    }

    #[test]
    fn every_measured_entry_point_is_declared_exported_and_documented() {
        let uncertain = declared(&read(UNCERTAIN));
        assert!(uncertain.contains("rm_fluidchannel_note_text"));
        let propagate: Vec<&String> = uncertain
            .iter()
            .filter(|name| name.ends_with("_propagate"))
            .collect();
        assert!(propagate.len() > 40, "found {}", propagate.len());
        for name in &propagate {
            let base = name.trim_end_matches("_propagate");
            for suffix in ["_u", "_f32_u", "_propagate_f32"] {
                let wanted = format!("{base}{suffix}");
                assert!(uncertain.contains(&wanted), "missing {wanted}");
            }
        }
        // Every declaration of the three headers is in the built library, and nothing else is.
        let mut names = declared(&read(PLAIN));
        names.extend(declared(&read(EXPANSION)));
        names.extend(uncertain.iter().cloned());
        if !tool_present("nm", "--version") {
            return;
        }
        let listing = Command::new("nm")
            .args(["-g", "--defined-only"])
            .arg(library())
            .output();
        let Ok(listing) = listing else {
            eprintln!("SKIP: nm did not start");
            return;
        };
        let text = String::from_utf8_lossy(&listing.stdout);
        let exported = exported_names(&text, cfg!(target_vendor = "apple"));
        assert_eq!(names, exported);
        // The scope page names the uncertain module list that the entry points implement.
        assert!(read("docs/uncertainty-scope.md").contains("_propagate"));
    }

    #[test]
    fn plain_header_has_no_measured_declaration() {
        let plain = read(PLAIN);
        for word in ["rm_measured", "_propagate", "_f32_u", "note_text"] {
            assert!(!plain.contains(word), "plain header mentions {word}");
        }
        assert!(!declared(&plain).iter().any(|name| name.ends_with("_u")));
    }

    #[test]
    fn binding_inventories_read_only_the_plain_header() {
        for file in [
            "java/src/test/java/com/ricemath/fluidchannel/CoverageTest.java",
            "csharp/tests/Program.cs",
        ] {
            let text = read(file);
            assert!(text.contains("ricemath_fluidchannel.h"), "{file}");
            assert!(!text.contains("uncertain.h"), "{file}");
        }
        for dir in ["go", "python", "r", "matlab", "fortran", "cobol"] {
            assert!(root().join(dir).is_dir(), "{dir} exists");
        }
        // These folders hold only a page while the package is in preparation.
        for page_only in ["swift", "php"] {
            assert!(
                !root().join(page_only).join("gate.sh").exists(),
                "{page_only}"
            );
        }
        for absent in ["ruby", "dart", "lua"] {
            assert!(!root().join(absent).exists(), "{absent} must stay absent");
        }
    }

    #[test]
    fn exported_names_match_on_macos_and_linux_listings() {
        let linux = "0000000000001000 T rm_fluidchannel_a\n0000000000001010 T rm_fluidchannel_b\n0000000000001020 T other_symbol\n";
        let macos = "0000000000001000 T _rm_fluidchannel_a\n0000000000001010 T _rm_fluidchannel_b\n0000000000001020 T _other_symbol\n";
        let want: BTreeSet<String> = ["rm_fluidchannel_a", "rm_fluidchannel_b"]
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(exported_names(linux, false), want);
        assert_eq!(exported_names(macos, true), want);
        // A Linux listing read as macOS: no underscore to take, names still match.
        assert_eq!(exported_names(linux, true), want);
    }

    #[test]
    fn missing_name_still_fails_the_comparison() {
        let listing = "0000000000001000 T _rm_fluidchannel_a\n";
        let exported = exported_names(listing, true);
        let expected: BTreeSet<String> = ["rm_fluidchannel_a", "rm_fluidchannel_missing"]
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_ne!(expected, exported);
        assert!(!exported.contains("rm_fluidchannel_missing"));
        assert!(exported_names("", true).is_empty());
    }

    #[test]
    fn page_names_uncertainty_section_after_the_plain_portion() {
        let page = read("docs/c-api.md");
        let plain_end = page.find("\n## Help\n").expect("help section");
        let measured = page
            .find("\n## Numbers with an uncertainty\n")
            .expect("uncertainty section");
        assert!(plain_end < measured);
        assert!(page.find("\n## Install\n").expect("install") < plain_end);
        let propagate = page.find("### The lower-level form").expect("last form");
        assert!(measured < propagate);
        let tail = page[propagate..].split("\n## ").next().expect("tail");
        assert!(
            tail.find("\n### ").is_none(),
            "the lower-level form is last"
        );
    }
}
