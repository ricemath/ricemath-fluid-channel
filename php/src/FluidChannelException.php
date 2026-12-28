<?php

declare(strict_types=1);

namespace RiceMath\FluidChannel;

/** A failed call. The fields are the error detail of the C library. */
final class FluidChannelException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $reason,
        public readonly string $field = '',
        public readonly int $status = 0,
        public readonly int $position = -1,
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        $text = $kind->name . ($field === '' ? '' : ' ' . $field) . ': ' . $reason;
        parent::__construct($text, $status);
    }
}
