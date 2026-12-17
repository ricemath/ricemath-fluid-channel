"""Edit the guide splits in tests/doc_examples.rs."""

from pathlib import Path

p = Path("tests/doc_examples.rs")
t = p.read_text()
t = t.replace(
    '.split("## What you can calculate")',
    '.split("These guides help you choose a calculation:")',
)
t = t.replace(
    '.and_then(|s| s.split("\\n## ").next())',
    '.and_then(|s| s.split("\\nThe index below").next())',
)
t = t.replace(
    'line.split_once("](docs/guide/")',
    'line.split_once("/blob/main/docs/guide/")',
)
p.write_text(t)
