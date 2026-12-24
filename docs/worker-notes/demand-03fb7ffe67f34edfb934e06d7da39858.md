Plan: read scope doc + java binding, add Measured overloads and *Propagate bound to C _propagate. Check dependency JAVA-1 state first.
Plan: group 1 of Java propagate: 7 weirs + 14 section funcs (21 methods x2 = 42 fns, under the 50-function cap). Generator tools/gen_java_propagate.py splices FluidChannel.java. Rest (uniform 10, step, culvert 4, sequent has no C propagate) left as continuation.
Group 1 (21 methods) generated, PropagateTest passes (50 ref rows). Next: run other Java tests, javadoc, commit; continuation: uniform/step/culvert groups.
All Java tests + javadoc green; committing. Remaining groups (uniform, step, culvert; sequent_depth lacks C propagate) are a continuation.
