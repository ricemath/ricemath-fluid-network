<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\FluidNetwork\FluidNetwork;

// Replays tests/fixtures/values.tsv (double) and values_f32.tsv (float), as the Java test does.
const SCALAR = [
    'reynolds', 'darcy_friction_factor', 'churchill_friction_factor', 'haaland_friction_factor',
    'hazen_williams_resistance',
];
const PAIR = [
    'hazen_williams_loss', 'darcy_weisbach_loss', 'colebrook_friction_factor', 'manning_loss',
    'minor_loss', 'emitter_flow', 'pressure_demand',
];

/** Replay one fixture file; give the count of rows and the names that were not replayed. */
function replay(string $file, string $suffix, float $eps, float $tiny): array
{
    $checked = 0;
    $skipped = [];
    foreach (file($file, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if ($line === '' || $line[0] === '#' || str_starts_with($line, "function\t")) {
            continue;
        }
        $f = explode("\t", $line);
        if (count($f) < 6 || $f[2] !== '-') {
            continue;
        }
        $in = array_map('floatval', explode(',', $f[1]));
        if (in_array($f[0], SCALAR, true)) {
            $got = FluidNetwork::{method_of($f[0]) . $suffix}(...$in);
        } elseif (in_array($f[0], PAIR, true)) {
            $entry = (int) array_shift($in);
            $got = FluidNetwork::{method_of($f[0]) . $suffix}(...$in)[$entry];
        } else {
            $skipped[$f[0]] = true;
            continue;
        }
        $bound = (float) $f[5] * ($eps * (float) $f[4] + $tiny);
        if (!(abs($got - (float) $f[3]) <= $bound)) {
            fail("{$f[0]}$suffix {$f[1]}: got $got, fixture {$f[3]}");
        }
        $checked++;
    }
    return [$checked, array_keys($skipped)];
}

$root = dirname(__DIR__, 2) . '/tests/fixtures/';
[$n64, $skip64] = replay($root . 'values.tsv', '', 2.0 ** -52, 2.2250738585072014e-308);
[$n32, $skip32] = replay($root . 'values_f32.tsv', 'F32', 2.0 ** -23, 1.1754943508222875e-38);
if ($n64 < 100 || $n32 < 100) {
    fail("only $n64 double rows and $n32 float rows were replayed");
}
foreach (array_unique(array_merge($skip64, $skip32)) as $name) {
    echo "not replayed: $name (the fixture rows need a table, a network or text input)\n";
}
echo "replay ok: $n64 double rows, $n32 float rows\n";
