printf '\n== language gates fail when their required tool is missing\n'
bin="$PWD/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done

for spec in "kotlin kotlinc" "php php" "swift swift" "vb dotnet"; do
  set -- $spec
  script="$1/gate.sh"
  tool="$2"
  if output=$(PATH="$bin" bash "$script" 2>&1); then
    status=0
  else
    status=$?
  fi
  if [ "$status" -ne 1 ] || ! printf '%s\n' "$output" | grep -Fxq "MISSING TOOL: $tool"; then
    printf 'gate: ERROR: %s did not fail with its missing-tool message (status %s)\n%s\n' \
      "$script" "$status" "$output" >&2
    exit 1
  fi
  if grep -q 'S[K]IPPED' "$script"; then
    printf 'gate: ERROR: %s contains a skipped-tool check\n' "$script" >&2
    exit 1
  fi
done

echo "language gates: missing-tool checks passed"
