<?php

declare(strict_types=1);

// The page of the package is in line with the code: markers, table lines and no false claims.
require __DIR__ . '/check.php';

$root = repoRoot();
$page = (string) file_get_contents($root . '/php/README.md');
check(!str_contains($page, 'in preparation'), 'the page still says: in preparation');
check(str_contains($page, '<!-- functions:start -->') && str_contains($page, '<!-- functions:end -->'), 'markers');
foreach (['Maven Central', 'Packagist', 'NuGet', 'composer require ricemath/'] as $claim) {
    check(!str_contains($page, $claim) || str_contains($page, "not on $claim"), "false claim: $claim");
}
check(str_contains($page, '## Release notes'), 'Release notes');
$wrapper = (string) file_get_contents($root . '/php/src/FluidChannel.php');
preg_match_all('/public static function (\w+)\(/', $wrapper, $m);
$bases = [];
foreach ($m[1] as $name) {
    $bases[(string) preg_replace('/(MeasuredF32|Measured|PropagateF32|Propagate|F32)$/', '', $name)] = true;
}
check(count($bases) > 0, 'no wrapper method found');
$missing = [];
foreach (array_keys($bases) as $base) {
    if (!str_contains($page, "| `FluidChannel::$base` |")) {
        $missing[] = $base;
    }
}
check($missing === [], 'the table of the page has no line for: ' . implode(', ', $missing));
echo 'page: ' . count($bases) . " table lines\n";
