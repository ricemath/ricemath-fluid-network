<?php

declare(strict_types=1);

namespace RiceMath\FluidNetwork;

use FFI;
use FFI\CData;

/** Loads the C library and converts values. The generated class FluidNetwork uses it. */
final class Library
{
    private const NAME = 'ricemath_fluid_network_capi';

    private static ?FFI $ffi = null;

    /** Give the FFI object. The order is RICEMATH_FLUID_NETWORK_LIB, php/lib/, the system search. */
    public static function ffi(): FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        $code = file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach (self::candidates() as $label => $path) {
            try {
                self::$ffi = FFI::cdef((string) $code, $path);
                return self::$ffi;
            } catch (FFI\Exception $e) {
                $tried[] = $label . ' ' . $path . ' (' . $e->getMessage() . ')';
            }
        }
        $reason = 'the library was not found. Tried: ' . implode('; ', $tried ?: ['nothing']);
        throw FluidNetworkException::of(ErrorKind::Library, $reason);
    }

    /** Forget the loaded library, so that the next call loads it again. */
    public static function reset(): void
    {
        self::$ffi = null;
    }

    /** @return array<string, string> */
    private static function candidates(): array
    {
        $file = match (PHP_OS_FAMILY) {
            'Darwin' => 'lib' . self::NAME . '.dylib',
            'Windows' => self::NAME . '.dll',
            default => 'lib' . self::NAME . '.so',
        };
        $list = [];
        $env = getenv('RICEMATH_FLUID_NETWORK_LIB');
        if (is_string($env) && $env !== '') {
            $list['RICEMATH_FLUID_NETWORK_LIB'] = $env;
        }
        $list['php/lib'] = dirname(__DIR__) . '/lib/' . $file;
        $list['system search'] = $file;
        return $list;
    }

    /** Raise the exception of a failed call. */
    public static function check(int $code, CData $detail): void
    {
        if ($code === 0) {
            return;
        }
        $set = $detail->set;
        $kind = ErrorKind::tryFrom($code & 0xFF) ?? ErrorKind::UnknownError;
        throw new FluidNetworkException(
            $kind,
            $code >> 8,
            ($set & 1) !== 0 ? (int) $detail->expected : null,
            ($set & 2) !== 0 ? (int) $detail->found : null,
            ($set & 4) !== 0 ? (int) $detail->index : null,
            ($set & 8) !== 0 ? (float) $detail->expected_value : null,
            ($set & 16) !== 0 ? (float) $detail->found_value : null,
            FFI::string($detail->field),
            FFI::string($detail->reason),
        );
    }

    /**
     * Read the first n items of a C array.
     *
     * @return list<float|int>
     */
    public static function items(CData $array, int $n): array
    {
        $out = [];
        for ($i = 0; $i < $n; $i++) {
            $out[] = $array[$i];
        }
        return $out;
    }

    /** Read a C measured output. */
    public static function measured(CData $m): MeasuredOut
    {
        $text = FFI::string(self::ffi()->rm_fluid_network_note_text($m->note));
        return new MeasuredOut((float) $m->value, (float) $m->std_dev, (int) $m->note, $text);
    }

    /** Make a C measured input. */
    public static function measuredIn(FFI $ffi, string $type, Measured $m): CData
    {
        $c = $ffi->new($type);
        $c->value = $m->value;
        $c->std_dev = $m->stdDev;
        return $c;
    }

    /** Copy a string to a C byte array. */
    public static function bytes(FFI $ffi, string $text): CData
    {
        $c = $ffi->new('uint8_t[' . max(1, strlen($text)) . ']');
        if ($text !== '') {
            FFI::memcpy($c, $text, strlen($text));
        }
        return $c;
    }

    /**
     * Copy a list of numbers to a C array.
     *
     * @param array<int|float> $values
     */
    public static function vector(FFI $ffi, string $type, array $values): CData
    {
        $c = $ffi->new($type . '[' . max(1, count($values)) . ']');
        $i = 0;
        foreach ($values as $v) {
            $c[$i++] = $v;
        }
        return $c;
    }

    /**
     * Copy a list of rows of a given width to a C array of arrays.
     *
     * @param array<array<int|float>> $rows
     */
    public static function table(FFI $ffi, string $type, int $width, array $rows): CData
    {
        $c = $ffi->new($type . '[' . max(1, count($rows)) . '][' . $width . ']');
        $i = 0;
        foreach ($rows as $row) {
            $j = 0;
            foreach ($row as $v) {
                $c[$i][$j++] = $v;
            }
            $i++;
        }
        return $c;
    }

    /**
     * Copy nested lists to one C array of the given type, such as double[3][2].
     *
     * @param array<mixed> $values
     */
    public static function fixed(FFI $ffi, string $type, array $values): CData
    {
        $c = $ffi->new($type);
        self::fill($c, $values);
        return $c;
    }

    /** @param array<mixed> $values */
    private static function fill(CData $target, array $values): void
    {
        $i = 0;
        foreach ($values as $v) {
            if (is_array($v)) {
                self::fill($target[$i], $v);
            } else {
                $target[$i] = $v;
            }
            $i++;
        }
    }

    /**
     * Call a propagate function.
     *
     * @param array<float> $value
     * @param array<float> $stdDev
     * @param array<array<float>|float>|null $corr
     * @param array{0: int, 1: int} $shape the count of inputs and of outputs
     */
    public static function propagate(
        string $name,
        string $type,
        array $shape,
        array $value,
        array $stdDev,
        ?array $corr,
        bool $gradient,
    ): PropagateResult {
        [$n, $m] = $shape;
        if (count($value) !== $n || count($stdDev) !== $n) {
            throw FluidNetworkException::of(ErrorKind::InvalidInput, "expected $n inputs");
        }
        $ffi = self::ffi();
        $flat = $corr === null ? null : array_merge(...array_map(
            static fn ($row): array => is_array($row) ? array_values($row) : [$row],
            $corr,
        ));
        $values = self::vector($ffi, $type, $value);
        $devs = self::vector($ffi, $type, $stdDev);
        $matrix = $flat === null ? null : self::vector($ffi, $type, $flat);
        $outValue = $ffi->new($type . '[' . $m . ']');
        $outDev = $ffi->new($type . '[' . $m . ']');
        $outNote = $ffi->new('int32_t[' . $m . ']');
        $grad = $gradient ? $ffi->new($type . '[' . ($m * $n) . ']') : null;
        $detail = $ffi->new('RmFluidnetworkErrorDetail');
        $code = $ffi->$name(
            $values, $devs, $matrix, $outValue, $outDev, $outNote, $grad, FFI::addr($detail),
        );
        self::check($code, $detail);
        $outputs = [];
        for ($i = 0; $i < $m; $i++) {
            $text = FFI::string($ffi->rm_fluid_network_note_text($outNote[$i]));
            $outputs[] = new MeasuredOut((float) $outValue[$i], (float) $outDev[$i], $outNote[$i], $text);
        }
        $rows = null;
        if ($grad !== null) {
            $rows = [];
            for ($i = 0; $i < $m; $i++) {
                $rows[] = array_map(static fn ($j): float => (float) $grad[$i * $n + $j], range(0, $n - 1));
            }
        }
        return new PropagateResult($outputs, $rows);
    }
}
