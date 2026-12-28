<?php

declare(strict_types=1);

namespace RiceMath\Conv;

/**
 * Loads the C library and moves data between PHP values and C memory.
 *
 * @internal Use the static methods of {@see Conv}.
 */
final class Native
{
    private static ?\FFI $ffi = null;

    /** The file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_conv_capi.dylib',
            'Windows' => 'ricemath_conv_capi.dll',
            default => 'libricemath_conv_capi.so',
        };
    }

    /**
     * The places that the loader tries, in order.
     *
     * @return list<string>
     */
    public static function candidates(): array
    {
        $list = [];
        $env = getenv('RICEMATH_CONV_LIB');
        if (is_string($env) && $env !== '') {
            $list[] = $env;
        }
        $list[] = dirname(__DIR__) . '/lib/' . self::fileName();
        $list[] = self::fileName();
        return $list;
    }

    /** Load the library (one time) and return the FFI object. */
    public static function ffi(): \FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach (self::candidates() as $path) {
            try {
                self::$ffi = \FFI::cdef($declarations, $path);
                return self::$ffi;
            } catch (\Throwable $error) {
                $tried[] = $path . ' (' . $error->getMessage() . ')';
            }
        }
        throw new ConvException(
            ErrorKind::LibraryNotFound,
            'the C library was not loaded; tried: ' . implode('; ', $tried)
            . '. Set RICEMATH_CONV_LIB, put the library in php/lib/, or install it in the system path.'
            . ' The ini setting ffi.enable must allow the call.'
        );
    }

    /**
     * Call one C function by its PHP name.
     *
     * @param array<string, mixed> $args the PHP arguments by name
     */
    public static function call(string $name, array $args): mixed
    {
        $sig = Signatures::TABLE[$name];
        $ffi = self::ffi();
        $detail = $ffi->new('RmConvErrorDetail');
        $lens = [];
        $keep = [];
        $outs = [];
        $cargs = [];
        foreach ($sig['params'] as [$role, $pname, $ctype, $link]) {
            switch ($role) {
                case 'array':
                    $values = self::list($args[$pname], $pname);
                    $keep[] = $cargs[] = self::fill($ffi, $ctype, $values, $pname);
                    $lens[$pname] = count($values);
                    break;
                case 'len':
                    $cargs[] = $lens[$link];
                    break;
                case 'scalar':
                    $cargs[] = self::scalar($ctype, $args[$pname], $pname);
                    break;
                case 'struct':
                    $keep[] = $struct = self::peakIn($ffi, $ctype, $args[$pname], $pname);
                    $cargs[] = \FFI::addr($struct);
                    break;
                case 'buf':
                    $cap = self::scalar('size_t', $args[$link], $link);
                    $cdata = $ffi->new($ctype . '[' . max($cap, 1) . ']');
                    $outs[$pname] = [$cdata, $cap, $ctype];
                    $cargs[] = $cdata;
                    break;
                case 'out':
                    $cdata = $ffi->new($ctype . '[1]');
                    $outs[$pname] = [$cdata, 1, $ctype];
                    $cargs[] = $cdata;
                    break;
                default:
                    $cargs[] = \FFI::addr($detail);
            }
        }
        $code = $ffi->{$sig['symbol']}(...$cargs);
        if ($sig['text']) {
            return \FFI::string($code);
        }
        if ($code !== 0) {
            throw self::failure($code, $detail);
        }
        return self::shape($sig, $outs);
    }

    /**
     * @param array<string, mixed> $sig
     * @param array<string, array{0: mixed, 1: int, 2: string}> $outs
     */
    private static function shape(array $sig, array $outs): mixed
    {
        $written = isset($outs['written']) ? (int) $outs['written'][0][0] : null;
        $fields = [];
        foreach ($sig['outputs'] as $name) {
            [$cdata, $cap, $ctype] = $outs[$name];
            $count = $written !== null ? min($written, $cap) : $cap;
            $fields[$name] = self::isBufferName($sig, $name)
                ? self::read($cdata, $ctype, $count)
                : $cdata[0];
        }
        return match ($sig['returns']) {
            'int', 'float', 'array' => reset($fields),
            'Uncertain' => new Uncertain(...array_values($fields)),
            default => new Result($fields),
        };
    }

    /** @param array<string, mixed> $sig */
    private static function isBufferName(array $sig, string $name): bool
    {
        foreach ($sig['params'] as [$role, $pname]) {
            if ($pname === $name) {
                return $role === 'buf';
            }
        }
        return false;
    }

    /** @return list<mixed> */
    private static function read(mixed $cdata, string $ctype, int $count): array
    {
        $list = [];
        for ($i = 0; $i < $count; $i++) {
            $list[] = str_starts_with($ctype, 'RmConvPeak') ? self::peakOut($cdata[$i]) : $cdata[$i];
        }
        return $list;
    }

    private static function peakOut(mixed $c): Peak
    {
        return new Peak(
            (int) $c->index, (float) $c->position, (float) $c->height, (float) $c->fit_height,
            (float) $c->prominence, (int) $c->left_base, (int) $c->right_base, (float) $c->width,
            (float) $c->left_x, (float) $c->right_x,
        );
    }

    private static function peakIn(\FFI $ffi, string $ctype, mixed $peak, string $name): mixed
    {
        if (!$peak instanceof Peak) {
            throw ConvException::argument($name, 'a Peak object is needed');
        }
        $c = $ffi->new($ctype);
        $c->index = $peak->index;
        $c->position = $peak->position;
        $c->height = $peak->height;
        $c->fit_height = $peak->fitHeight;
        $c->prominence = $peak->prominence;
        $c->left_base = $peak->leftBase;
        $c->right_base = $peak->rightBase;
        $c->width = $peak->width;
        $c->left_x = $peak->leftX;
        $c->right_x = $peak->rightX;
        return $c;
    }

    /** @return list<int|float> */
    private static function list(mixed $value, string $name): array
    {
        if (!is_array($value)) {
            throw ConvException::argument($name, 'an array is needed');
        }
        return array_values($value);
    }

    /** @param list<int|float> $values */
    private static function fill(\FFI $ffi, string $ctype, array $values, string $name): mixed
    {
        $cdata = $ffi->new($ctype . '[' . max(count($values), 1) . ']');
        foreach ($values as $i => $value) {
            $cdata[$i] = self::scalar($ctype, $value, $name);
        }
        return $cdata;
    }

    private static function scalar(string $ctype, mixed $value, string $name): int|float
    {
        if ($ctype === 'double' || $ctype === 'float') {
            if (!is_int($value) && !is_float($value)) {
                throw ConvException::argument($name, 'a number is needed');
            }
            return (float) $value;
        }
        if (!is_int($value)) {
            throw ConvException::argument($name, 'an integer is needed');
        }
        if ($value < 0 && ($ctype === 'size_t' || $ctype === 'uint64_t')) {
            throw ConvException::argument($name, 'a value below zero is not allowed');
        }
        return $value;
    }

    private static function failure(int $code, mixed $detail): ConvException
    {
        $kind = ErrorKind::tryFrom($code & 0xff) ?? ErrorKind::UnknownError;
        $field = \FFI::string($detail->field);
        $reason = \FFI::string($detail->reason);
        return new ConvException(
            $kind,
            $kind->name . ($field !== '' ? ': ' . $field : '') . ($reason !== '' ? ': ' . $reason : ''),
            $code >> 8,
            (int) $detail->set,
            (int) $detail->expected,
            (int) $detail->found,
            (int) $detail->index,
            (float) $detail->expected_value,
            (float) $detail->found_value,
            $field,
            $reason,
        );
    }
}
