<?php

declare(strict_types=1);

// Every function of the C headers has a call in the wrapper or a line in not-in-this-package.tsv.
require __DIR__ . '/check.php';

$root = repoRoot();
$names = [];
foreach (glob($root . '/capi/include/*.h') ?: [] as $header) {
    preg_match_all('/^[A-Za-z][^(\n]*?\b(rm_fluidchannel_[a-z0-9_]+)\(/m', (string) file_get_contents($header), $m);
    foreach ($m[1] as $name) {
        $names[$name] = true;
    }
}
check(count($names) > 0, 'no function found in the C headers');

$wrapper = (string) file_get_contents($root . '/php/src/FluidChannel.php');
preg_match_all("/'(rm_fluidchannel_[a-z0-9_]+)'/", $wrapper, $m);
$called = array_flip($m[1]);

$excused = [];
foreach (file($root . '/php/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
    if (str_starts_with($line, '#')) {
        continue;
    }
    [$function, $reason] = array_pad(explode("\t", $line, 2), 2, '');
    check(trim($reason) !== '', "not-in-this-package.tsv: $function has no reason");
    $excused[$function] = true;
}

$missing = [];
foreach (array_keys($names) as $name) {
    if (!isset($called[$name]) && !isset($excused[$name])) {
        $missing[] = $name;
    }
}
check($missing === [], 'no PHP call and no line in not-in-this-package.tsv for: ' . implode(', ', $missing));
$unknown = array_diff(array_keys($called), array_keys($names));
check($unknown === [], 'the wrapper calls names that the headers do not have: ' . implode(', ', $unknown));
echo 'coverage: ' . count($names) . " C functions, " . count($excused) . " excused\n";
