# Worker notes: FCHAN-GITHUB-GATE-RUNS-ONLY-FOR-SHARED-BRANCHES
- Found the ci.yml trigger, concurrency block, CHANGELOG line and the gate-prerequisites.mjs assertion already changed on this branch (committed before this run).
- Review findings were about gate-prerequisites.mjs being outside scope; the packet now allows it, and the hint permits the one-assertion update.
- Ran `node --test .github/workflows/gate-prerequisites.mjs` -> 145 pass, 0 fail (the failing check from the review).
- Not run: whole tools/gate.sh (time limit). Remaining check is the factory's full gate.
- Last line: no code change needed beyond the notes file; committing evidence now.
