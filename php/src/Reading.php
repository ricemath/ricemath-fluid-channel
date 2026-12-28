<?php

declare(strict_types=1);

namespace RiceMath\FluidChannel;

/** The result of a call with a standard deviation. */
final readonly class Reading
{
    /**
     * @param list<float> $gradient the derivative of the value for each input (empty when not given)
     */
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public string $noteText,
        public array $gradient = [],
    ) {
    }
}
