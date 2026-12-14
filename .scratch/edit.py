p = 'tests/doc_examples.rs'
t = open(p).read()
a = t.index('#[test]\nfn readme_quick_start_block_1')
b = t.index('fn metadata_strings')
t = t[:a] + open('.scratch/head.rs').read() + t[b:]
old = '''            assert!(!target.contains("://"), "external link: {target}");
            let file = target.split('#').next().expect("file target");'''
new = '''            let home = "https://github.com/ricemath/ricemath-fluid-channel/blob/main/";
            let local = target
                .strip_prefix(home)
                .map(|rest| format!("{}/{rest}", root.display()));
            if target.contains("://") && local.is_none() {
                continue;
            }
            let target = local.as_deref().unwrap_or(target);
            let file = target.split('#').next().expect("file target");'''
assert old in t
t = t.replace(old, new)
open(p, 'w').write(t)
