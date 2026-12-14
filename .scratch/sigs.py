import re,glob
out={}
for f in glob.glob('src/*.rs'):
    t=open(f).read()
    for m in re.finditer(r'^\s*pub (?:const )?fn (\w+)(<[^>]*>)?\((.*?)\)\s*(->\s*[^{;]*)?[{;]',t,re.M|re.S):
        out.setdefault(m.group(1),[]).append((f,m.group(2),' '.join(m.group(3).split()),' '.join((m.group(4) or '').split())))
for k,v in sorted(out.items()): print(k,v)
