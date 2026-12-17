"""Edit tests/readme_for_users.rs in place."""

from pathlib import Path

p = Path("tests/readme_for_users.rs")
t = p.read_text()
old = "let first = intro.lines().find(|line| !line.trim().is_empty());"
new = (
    "let first = intro\n        .lines()\n"
    '        .find(|line| !line.trim().is_empty() && !line.starts_with("**Languages:**"));'
)
assert old in t
t = t.replace(old, new)
p.write_text(t)
