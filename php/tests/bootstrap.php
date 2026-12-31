<?php

declare(strict_types=1);

// Shared set-up of the test programs: all errors are on, and any notice or deprecation fails.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): never {
    fwrite(STDERR, "PHP message ($no): $text at $file:$line\n");
    exit(1);
});

spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\FluidNetwork\\';
    if (str_starts_with($class, $prefix)) {
        require dirname(__DIR__) . '/src/' . substr($class, strlen($prefix)) . '.php';
    }
});

/** Stop the program with exit code 1 and a message. */
function fail(string $message): never
{
    fwrite(STDERR, "FAIL: $message\n");
    exit(1);
}

/** Give the camelCase method name of a snake_case C name without its prefix. */
function method_of(string $cname): string
{
    $base = (string) preg_replace('/^rm_fluid_?network_/', '', $cname);
    return lcfirst(str_replace(' ', '', ucwords(str_replace('_', ' ', $base))));
}

/** Give the C function names that the headers declare. */
function header_functions(): array
{
    $root = dirname(__DIR__, 2) . '/capi/include/';
    $names = [];
    foreach (['ricemath_fluidnetwork.h', 'ricemath_fluid_network_uncertain.h', 'ricemath_fluidnetwork_forms.h'] as $file) {
        $text = (string) file_get_contents($root . $file);
        preg_match_all('/(?:int32_t|const char \*)\s*(rm_\w+)\(/', $text, $found);
        $names = array_merge($names, $found[1]);
    }
    return array_values(array_unique($names));
}
