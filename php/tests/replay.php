<?php

declare(strict_types=1);

// Replay the rows of tests/fixtures/values.tsv and values_f32.tsv, with the tolerances of the Java test.
require __DIR__ . '/check.php';

use RiceMath\FluidChannel\Culvert;
use RiceMath\FluidChannel\FluidChannel;
use RiceMath\FluidChannel\FluidChannelException;
use RiceMath\FluidChannel\Reach;
use RiceMath\FluidChannel\Section;

function number(string $text): float
{
    return match ($text) {
        'nan' => NAN,
        'inf' => INF,
        '-inf' => -INF,
        default => (float) $text,
    };
}

function camelCase(string $s): string
{
    return lcfirst(str_replace(' ', '', ucwords(str_replace('_', ' ', $s))));
}

/** @param list<string> $v the variant parts */
function section(array $v): Section
{
    return match ($v[0]) {
        'rect' => Section::rectangle(number($v[1])),
        'trap' => Section::trapezoid(number($v[1]), number($v[2])),
        'tri' => Section::triangle(number($v[1])),
        'circ' => Section::circle(number($v[1])),
        default => fail("section {$v[0]}"),
    };
}

/** @return list<mixed> */
function arguments(ReflectionMethod $method, string $function, string $variant, array $a): array
{
    $parts = explode('/', explode('@', $variant)[0]);
    $out = [];
    $next = 0;
    $culvert = str_starts_with($function, 'culvert_');
    foreach ($method->getParameters() as $p) {
        $type = (string) $p->getType();
        if ($type === Section::class) {
            $out[] = section($parts);
        } elseif ($type === Culvert::class) {
            [$length, $n, $loss] = [number($a[1]), number($a[2]), number($a[3])];
            $out[] = $parts[0] === 'box'
                ? Culvert::box(number($parts[1]), number($parts[2]), $length, $n, $loss)
                : Culvert::circular(number($parts[1]), $length, $n, $loss);
        } elseif ($type === Reach::class) {
            $out[] = new Reach(number($a[$next]), number($a[$next + 1]), number($a[$next + 2]), number($a[$next + 3]), number($a[$next + 4]));
            $next += 5;
        } elseif ($type === 'int') {
            $out[] = (int) explode('@', $variant)[1];
        } else {
            $out[] = number($a[$next]);
            $next = ($culvert && $next === 0) ? 4 : $next + 1;
        }
    }
    return $out;
}

/** @return array{0: int, 1: int, 2: array<string, true>} */
function replay(string $file, bool $f32, array &$seen): array
{
    $eps = $f32 ? 1.1920928955078125e-7 : 2.220446049250313e-16;
    $values = 0;
    $errors = 0;
    foreach (file($file, FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
        if (str_starts_with($line, '#') || str_starts_with($line, 'function' . "\t")) {
            continue;
        }
        $c = explode("\t", $line);
        $seen[$c[0]] = true;
        $name = camelCase($c[0]) . ($f32 ? 'F32' : '');
        $method = new ReflectionMethod(FluidChannel::class, $name);
        $args = arguments($method, $c[0], $c[1], array_slice($c, 2, 8));
        $label = basename($file) . " {$c[0]} {$c[1]} " . implode(',', array_slice($c, 2, 8));
        $result = null;
        $error = null;
        try {
            $result = $method->invoke(null, ...$args);
        } catch (FluidChannelException $e) {
            $error = $e;
        }
        if ($c[10] !== '-') {
            $want = explode(':', $c[10]);
            check($error !== null, "$label: expected error {$c[10]}");
            check($want[0] === $error->kind->name, "$label kind {$error->kind->name} expected {$want[0]}");
            if (isset($want[1])) {
                check($want[1] === $error->field, "$label field {$error->field} expected {$want[1]}");
            }
            $errors++;
        } elseif ($c[11] !== '-') {
            check($error === null, "$label: unexpected error " . ($error?->getMessage() ?? ''));
            $expected = number($c[11]);
            $tolerance = number($c[14]) * $eps * number($c[13]);
            check(abs($result - $expected) <= $tolerance, "$label: got $result expected $expected tolerance $tolerance");
            $values++;
        }
    }
    return [$values, $errors];
}

$dir = repoRoot() . '/tests/fixtures';
$seen = [];
[$v1, $e1] = replay($dir . '/values.tsv', false, $seen);
[$v2, $e2] = replay($dir . '/values_f32.tsv', true, $seen);
check($v1 + $v2 > 1000 && $e1 + $e2 > 100, "too few rows replayed: $v1+$v2 / $e1+$e2");
// Name each plain function that has no replay data.
$ref = new ReflectionClass(FluidChannel::class);
foreach ($ref->getMethods() as $m) {
    if (preg_match('/(Measured|Propagate)/', $m->getName()) === 1 || str_ends_with($m->getName(), 'F32')) {
        continue;
    }
    $snake = strtolower((string) preg_replace('/[A-Z]/', '_$0', $m->getName()));
    if (!isset($seen[$snake])) {
        echo "no replay data: $snake (the fixtures have no rows for it)\n";
    }
}
echo "replay: $v1 double and $v2 float values, " . ($e1 + $e2) . " errors agree\n";
