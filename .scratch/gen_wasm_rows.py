p='wasm/src/lib.rs'; s=open(p).read()
s=s.replace("[0, 40, u32::MAX]","[0, 50, u32::MAX]")
s=s.replace("[&CStr; 40]","[&CStr; 50]").replace("function_count() -> u32 { 40 }","function_count() -> u32 { 50 }")
s=s.replace('''match i { 9 | 10 | 27 | 28 => "diameter", 24 | 39 => "angle", _ => "width" }''','''match i { 9 | 10 | 27 | 28 => "diameter", 24 | 39 => "angle", 40..=43 => "c", 44..=49 => "bottom_width", _ => "width" }''')
s=s.replace('''    (series, $m:ident::$f:ident,''','''    (compound, $m:ident::$f:ident, $bw:ident, $ss:ident, $bh:ident, $lw:ident, $rw:ident, $d:ident) => { ricemath_fluid_channel::$m::$f(&ricemath_fluid_channel::shapes::Compound { bottom_width: $bw, side_slope: $ss, bank_height: $bh, left_width: $lw, right_width: $rw }, $d).map(|v| vec![v.to_f64()]) };
    (conveyance, $m:ident::$f:ident, $bw:ident, $ss:ident, $bh:ident, $lw:ident, $rw:ident, $d:ident, $nm:ident, $np:ident, $k:ident) => { ricemath_fluid_channel::$m::$f(&ricemath_fluid_channel::shapes::Compound { bottom_width: $bw, side_slope: $ss, bank_height: $bh, left_width: $lw, right_width: $rw }, $d, $nm, $np, $k).map(|v| vec![v.to_f64()]) };
    (series, $m:ident::$f:ident,''',1)
rows=[]
n=40
F=lambda x:f"T::from_f64({x})"
for nm in ["area","wetted_perimeter","top_width","hydraulic_radius"]:
    f="parabola_"+nm
    rows.append(f'    {n}, c"{f}", shapes::{f}, scalar, ["c", "depth"], c:float, depth:float => [1.5, 4.0], vec![ok(ricemath_fluid_channel::shapes::{f}({F(1.5)}, {F(4.0)})).to_f64()];')
    n+=1
cp='bottom_width:float, side_slope:float, bank_height:float, left_width:float, right_width:float, depth:float'
cn='"bottom_width", "side_slope", "bank_height", "left_width", "right_width", "depth"'
cv=[4.0,1.0,1.5,10.0,8.0,2.5]
comp="ricemath_fluid_channel::shapes::Compound { bottom_width: %s, side_slope: %s, bank_height: %s, left_width: %s, right_width: %s }"%tuple(F(x) for x in cv[:5])
for nm in ["flow_area","wetted_perimeter","top_width","hydraulic_radius"]:
    f="compound_"+nm
    rows.append(f'    {n}, c"{f}", shapes::{f}, compound, [{cn}], {cp} => {cv}, vec![ok(ricemath_fluid_channel::shapes::{f}(&{comp}, {F(2.5)})).to_f64()];')
    n+=1
cv2=cv+[0.03,0.06,1.0]
for m in ["dcm","scm"]:
    f="compound_conveyance_"+m
    rows.append(f'    {n}, c"{f}", shapes::{f}, conveyance, [{cn}, "n_main", "n_plain", "k"], {cp}, n_main:float, n_plain:float, k:float => {cv2}, vec![ok(ricemath_fluid_channel::shapes::{f}(&{comp}, {F(2.5)}, {F(0.03)}, {F(0.06)}, {F(1.0)})).to_f64()];')
    n+=1
a="    39, c\"v_notch_weir_head\""
i=s.index(a); j=s.index("\n",i)
s=s[:j+1]+"\n".join(rows)+"\n"+s[j+1:]
open(p,'w').write(s)
