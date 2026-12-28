<?php

declare(strict_types=1);

// A failed call throws FluidChannelException with the fields of the C error detail.
require __DIR__ . '/check.php';

use RiceMath\FluidChannel\ErrorKind;
use RiceMath\FluidChannel\FluidChannel as F;
use RiceMath\FluidChannel\FluidChannelException;
use RiceMath\FluidChannel\Section;

try {
    F::flowArea(Section::rectangle(3.0), 0.0);
    fail('no exception for depth 0');
} catch (FluidChannelException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'kind');
    check($e->field === 'depth', 'field ' . $e->field);
    check($e->position === 1, 'position ' . $e->position);
    check($e->reason !== '', 'reason');
}
try {
    F::flowArea(Section::rectangle(NAN), 1.0);
    fail('no exception for NaN width');
} catch (FluidChannelException $e) {
    check($e->field === 'width', 'field of NaN width: ' . $e->field);
    check($e->position === 0, 'position of the section');
}
try {
    F::flowAreaPropagate(Section::rectangle(3.0), 1.0, [0.0, -1.0, 0.0]);
    fail('no exception for a negative deviation');
} catch (FluidChannelException $e) {
    check($e->field === 'std_dev', 'field of a bad deviation: ' . $e->field);
}
check(F::errorKind(2 + 256) === 2, 'errorKind');
check(F::errorKindName(1) === 'invalid_input', 'errorKindName ' . F::errorKindName(1));
$r = F::flowAreaPropagate(Section::rectangle(3.0), 0.5, [0.0, 0.1, 0.01]);
check(abs($r->value - 1.5) < 1e-12 && count($r->gradient) === 3, 'propagate value and gradient');
$m = F::flowAreaMeasured(
    Section::rectangle(new RiceMath\FluidChannel\Measured(3.0)),
    new RiceMath\FluidChannel\Measured(0.5, 0.01),
);
check(abs($m->stdDev - 0.03) < 1e-12 && $m->note === 0 && $m->noteText === '', 'measured result');
echo "errors: ok\n";
