//! probe
use ricemath_fluid_channel::*;
#[test] fn p() {
  let s = Section::Triangular{side_slope:1.5};
  for (q,y,dx) in [(1.0,0.5,10.0),(1.0,1.0,10.0),(1.0,1.0,-10.0),(0.5,0.8,10.0),(1.0,0.5,-10.0)] {
    println!("{q} {y} {dx} {:?} {:?}", standard_step_depth(s,q,0.013,0.001,1.0,9.81,y,dx), normal_depth(s,q,0.013,0.001,1.0));
  }
}
