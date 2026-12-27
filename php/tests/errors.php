<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\FluidNetwork\ErrorKind;
use RiceMath\FluidNetwork\FluidNetwork;
use RiceMath\FluidNetwork\FluidNetworkException;
use RiceMath\FluidNetwork\Measured;

// A rejected call throws the one exception, with the kind and the detail of the C library.
try {
    FluidNetwork::reynolds(0.1, 0.0, 1e-6);
    fail('a zero diameter did not throw');
} catch (FluidNetworkException $e) {
    if ($e->kind !== ErrorKind::InvalidInput || $e->argumentPosition !== 2) {
        fail('wrong kind or position: ' . $e->getMessage());
    }
    if ($e->field === '' || $e->reason === '') {
        fail('the field and the reason are empty');
    }
}
try {
    FluidNetwork::reynoldsPropagate([0.1, 0.2], [0.0, 0.0]);
    fail('a wrong input count did not throw');
} catch (FluidNetworkException $e) {
    if ($e->kind !== ErrorKind::InvalidInput) {
        fail('wrong kind for a wrong input count');
    }
}
// A result with a deviation has a note; exact inputs give no deviation.
$r = FluidNetwork::reynoldsU(new Measured(0.1, 0.002), new Measured(0.2, 0.001), Measured::exact(1e-6));
if (abs($r->value - FluidNetwork::reynolds(0.1, 0.2, 1e-6)) > 0.0 || $r->stdDev <= 0.0 || $r->note !== 0) {
    fail('the measured result is wrong');
}
$p = FluidNetwork::reynoldsPropagate([0.1, 0.2, 1e-6], [0.002, 0.001, 0.0], null, true);
if (count($p->outputs) !== 1 || $p->gradient === null || count($p->gradient[0]) !== 3) {
    fail('the propagate result has the wrong shape');
}
if (FluidNetwork::errorKind(2) === 0 || FluidNetwork::errorKindName(2) === '') {
    fail('the kind functions answer nothing');
}
echo "errors ok\n";
