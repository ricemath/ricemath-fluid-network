<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

// The page has the sections that users need, and a table row for each function.
$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
if (str_contains($page, 'package: in preparation')) {
    fail('the page says that the package is in preparation');
}
foreach (['## Install', '## Errors', '## Release notes', '<!-- php-functions:begin -->'] as $part) {
    if (!str_contains($page, $part)) {
        fail("the page has no $part");
    }
}
$missing = [];
foreach (header_functions() as $name) {
    if (str_ends_with($name, '_ratio') || str_ends_with($name, '_i64')) {
        continue;
    }
    $base = (string) preg_replace(
        ['/^rm_fluid_?network_/', '/_u$/', '/_propagate(_f32)?$/', '/_f32$/'],
        '',
        $name,
    );
    $row = '| `' . $base . '` |';
    if (!str_contains($page, $row) && !str_contains($page, 'Not in this package: `' . $base . '`')) {
        $missing[$base] = true;
    }
}
if ($missing !== []) {
    fail('no table row for: ' . implode(', ', array_keys($missing)));
}
foreach (['Maven Central', 'Packagist', 'NuGet'] as $word) {
    if (stripos($page, $word) !== false && !str_contains($page, "not on $word")) {
        fail("the page names $word");
    }
}
echo "page ok\n";
