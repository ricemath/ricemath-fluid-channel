//! The Ada package has its final author and maintainer fields (read at run time).
//! When the ada/ folder is not in the package, the test prints a message and passes.

use std::fs;
use std::path::Path;

#[test]
fn ada_package_author_and_maintainer_fields() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("ada").is_dir() {
        eprintln!("ada/ is not in this package; skipping ada_package_author_and_maintainer_fields");
        return;
    }
    let path = root.join("ada/alire.toml");
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read ada/alire.toml: {e}"));
    let lines: Vec<&str> = text.lines().collect();
    assert!(
        lines.contains(&r#"authors = ["Kevin J. Rice"]"#),
        "ada/alire.toml: authors line is wrong"
    );
    assert!(
        lines.contains(&r#"maintainers = ["Kevin J. Rice <info@ricemath.com>"]"#),
        "ada/alire.toml: maintainers line is wrong"
    );
    assert!(
        lines.contains(&"maintainers-logins = []"),
        "ada/alire.toml: maintainers-logins line is wrong"
    );
}
