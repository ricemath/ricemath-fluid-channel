p='tests/readme_for_users.rs'
t=open(p).read()
old='let first = intro.lines().find(|line| !line.trim().is_empty());'
new='let first = intro\n        .lines()\n        .find(|line| !line.trim().is_empty() && !line.starts_with("**Languages:**"));'
assert old in t
t=t.replace(old,new)
open(p,'w').write(t)
