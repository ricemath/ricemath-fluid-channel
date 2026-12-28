<?php

declare(strict_types=1);

namespace RiceMath\FluidChannel;

/** The flow data of a reach. */
final readonly class Reach
{
    public function __construct(
        public float|Measured $discharge,
        public float|Measured $n,
        public float|Measured $slope,
        public float|Measured $k = 1.0,
        public float|Measured $g = 9.80665,
    ) {
    }

    /** @return array<string, float|Measured|int> the C field names and values */
    public function fields(): array
    {
        return [
            'discharge' => $this->discharge, 'n' => $this->n, 'slope' => $this->slope,
            'k' => $this->k, 'g' => $this->g,
        ];
    }
}
