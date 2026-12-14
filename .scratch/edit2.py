p='tests/doc_examples.rs'
t=open(p).read()
t=t.replace('.split("## What you can calculate")','.split("These guides help you choose a calculation:")')
t=t.replace('.and_then(|s| s.split("\\n## ").next())','.and_then(|s| s.split("\\nThe index below").next())')
t=t.replace('line.split_once("](docs/guide/")','line.split_once("/blob/main/docs/guide/")')
open(p,'w').write(t)
