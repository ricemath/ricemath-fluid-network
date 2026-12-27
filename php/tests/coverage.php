<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\FluidNetwork\FluidNetwork;

// Each function of the C headers needs a wrapper method or a line in not-in-this-package.tsv.
$names = header_functions();
if ($names === []) {
    fail('no function was found in the C headers');
}
$skipped = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    if ($line === '' || $line[0] === '#') {
        continue;
    }
    $parts = explode("\t", $line);
    if (count($parts) < 2 || trim($parts[1]) === '') {
        fail("not-in-this-package.tsv: a line needs a function, a tab and a reason: $line");
    }
    $skipped[$parts[0]] = $parts[1];
}
$missing = [];
foreach ($names as $name) {
    if (!method_exists(FluidNetwork::class, method_of($name)) && !isset($skipped[$name])) {
        $missing[] = $name;
    }
}
if ($missing !== []) {
    fail('no wrapper and no reason for: ' . implode(', ', $missing));
}
echo 'coverage ok: ', count($names), ' functions, ', count($skipped), " not in this package\n";
