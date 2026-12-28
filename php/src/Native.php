<?php

declare(strict_types=1);

namespace RiceMath\FluidChannel;

/** Calls a C function from the text of its parameters. */
final class Native
{
    private const STRUCT = '/^rm_fluidchannel_(section|reach|culvert)/';

    /** Call a function that has no error detail. */
    public static function simple(string $symbol, array $args): mixed
    {
        $result = Library::ffi()->$symbol(...$args);
        return $result instanceof \FFI\CData ? \FFI::string($result) : $result;
    }

    /** Fill a C struct from the fields of a PHP value. */
    private static function fill(\FFI\CData $struct, array $fields): void
    {
        foreach ($fields as $name => $value) {
            if ($value instanceof Measured || is_object($struct->$name)) {
                $measured = $value instanceof Measured ? $value : new Measured((float) $value);
                $struct->$name->value = $measured->value;
                $struct->$name->std_dev = $measured->stdDev;
            } else {
                $struct->$name = $value;
            }
        }
    }

    /** Make a C array from a PHP list. */
    private static function vector(string $type, array $values): \FFI\CData
    {
        $array = Library::ffi()->new($type . '[' . max(1, count($values)) . ']');
        foreach (array_values($values) as $i => $v) {
            $array[$i] = (float) $v;
        }
        return $array;
    }

    /** Flatten a correlation matrix (rows or one list). */
    private static function flat(array $matrix): array
    {
        $out = [];
        array_walk_recursive($matrix, static function ($v) use (&$out): void {
            $out[] = $v;
        });
        return $out;
    }

    /**
     * Call a function with an error detail.
     *
     * @param list<string> $params the C parameter texts, in order
     * @param list<mixed> $args the PHP inputs, in order
     */
    public static function call(string $symbol, array $params, array $args): mixed
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_fluidchannel_error_detail');
        $cargs = [];
        $outs = [];
        $next = 0;
        $count = 0;
        $stdLen = 0;
        $vector = false;
        $keep = [];
        foreach ($params as $text) {
            preg_match('/^(?:const )?(.*?)\s*(\*?)\s*(\w+)$/', $text, $m);
            [, $base, $pointer, $name] = $m;
            if ($name === 'detail') {
                $cargs[] = \FFI::addr($detail);
            } elseif ($pointer === '' && str_ends_with($name, '_len')) {
                $vector = true;
                $cargs[] = $count;
            } elseif ($pointer !== '' && in_array($name, ['std_dev', 'stations', 'corr'], true)) {
                $value = $args[$next++];
                if ($name === 'corr') {
                    $cargs[] = $value === null ? null : self::vector($base, self::flat($value));
                } else {
                    $count = count($value);
                    $stdLen = $name === 'std_dev' ? $count : $stdLen;
                    $cargs[] = self::vector($base, $value);
                }
            } elseif ($pointer !== '' && preg_match(self::STRUCT, $base) === 1) {
                $struct = $ffi->new($base);
                self::fill($struct, $args[$next++]->fields());
                $keep[] = $struct;
                $cargs[] = \FFI::addr($struct);
            } elseif ($pointer !== '' && str_starts_with($base, 'rm_measured_out')) {
                $outs['out_struct'] = $ffi->new($base);
                $cargs[] = \FFI::addr($outs['out_struct']);
            } elseif ($pointer !== '') {
                $size = $name === 'out_grad' ? max(1, $stdLen) : ($name === 'out' ? max(1, $count) : 1);
                $outs[$name] = $ffi->new($base . '[' . $size . ']');
                $cargs[] = $outs[$name];
            } elseif (str_starts_with($base, 'rm_measured')) {
                $measured = $args[$next++];
                $struct = $ffi->new($base);
                $struct->value = $measured->value;
                $struct->std_dev = $measured->stdDev;
                $cargs[] = $struct;
            } else {
                $value = $args[$next++];
                $cargs[] = str_contains($base, 'int') ? (int) $value : (float) $value;
            }
        }
        $status = $ffi->$symbol(...$cargs);
        if ($status !== 0) {
            throw self::error($status, $detail);
        }
        return self::result($outs, $stdLen, $count, $vector);
    }

    /** Make the result of a successful call. */
    private static function result(array $outs, int $stdLen, int $count, bool $vector): mixed
    {
        if (isset($outs['out_value'])) {
            $gradient = [];
            for ($i = 0; $i < $stdLen; $i++) {
                $gradient[] = $outs['out_grad'][$i];
            }
            return self::reading(
                $outs['out_value'][0],
                $outs['out_std_dev'][0],
                $outs['out_note'][0],
                $gradient,
            );
        }
        if (isset($outs['out_struct'])) {
            $s = $outs['out_struct'];
            return self::reading($s->value, $s->std_dev, $s->note, []);
        }
        $out = $outs['out'];
        if ($vector) {
            $list = [];
            for ($i = 0; $i < $count; $i++) {
                $list[] = $out[$i];
            }
            return $list;
        }
        return $out[0];
    }

    private static function reading(float $value, float $stdDev, int $note, array $gradient): Reading
    {
        $text = $note === 0 ? '' : \FFI::string(Library::ffi()->rm_fluidchannel_note_text($note));
        return new Reading($value, $stdDev, $note, $text, $gradient);
    }

    /** Make the exception of a failed call. */
    private static function error(int $status, \FFI\CData $detail): FluidChannelException
    {
        $kind = ErrorKind::tryFrom($status % 256) ?? ErrorKind::UnknownError;
        $set = (int) $detail->set;
        $field = \FFI::string($detail->field);
        $reason = \FFI::string($detail->reason);
        return new FluidChannelException(
            $kind,
            $reason,
            $field,
            $status,
            intdiv($status, 256) - 1,
            ($set & 1) !== 0 ? (int) $detail->expected : null,
            ($set & 2) !== 0 ? (int) $detail->found : null,
            ($set & 4) !== 0 ? (int) $detail->index : null,
            ($set & 8) !== 0 ? (float) $detail->expected_value : null,
            ($set & 16) !== 0 ? (float) $detail->found_value : null,
        );
    }
}
