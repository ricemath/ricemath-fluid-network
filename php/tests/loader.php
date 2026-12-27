<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\FluidNetwork\ErrorKind;
use RiceMath\FluidNetwork\FluidNetwork;
use RiceMath\FluidNetwork\FluidNetworkException;
use RiceMath\FluidNetwork\Library;

// The loader tries RICEMATH_FLUID_NETWORK_LIB, then php/lib/, then the system search.
$good = getenv('RICEMATH_FLUID_NETWORK_LIB');
if (!is_string($good) || !is_file($good)) {
    fail('RICEMATH_FLUID_NETWORK_LIB must name the built library');
}
putenv('RICEMATH_FLUID_NETWORK_LIB=/nonexistent/libricemath_fluid_network_capi.so');
Library::reset();
if (is_file(dirname(__DIR__) . '/lib/libricemath_fluid_network_capi.so')) {
    echo "loader: php/lib has a library, the failure case is not tested\n";
} else {
    try {
        FluidNetwork::version();
        fail('a missing library did not throw');
    } catch (FluidNetworkException $e) {
        $text = $e->getMessage();
        foreach (['/nonexistent/', 'php/lib', 'system search'] as $part) {
            if (!str_contains($text, $part)) {
                fail("the message does not name what was tried ($part): $text");
            }
        }
        if ($e->kind !== ErrorKind::Library) {
            fail('wrong kind for a load fault');
        }
    }
}
putenv('RICEMATH_FLUID_NETWORK_LIB=' . $good);
Library::reset();
if (FluidNetwork::version() === '') {
    fail('the library gives no version');
}
echo "loader ok\n";
