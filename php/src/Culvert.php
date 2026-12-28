<?php

declare(strict_types=1);

namespace RiceMath\FluidChannel;

/** A culvert barrel with its length, roughness and entrance loss. */
final readonly class Culvert
{
    /** @param array<string, float|Measured|int> $values */
    private function __construct(private array $values)
    {
    }

    public static function circular(
        float|Measured $diameter,
        float|Measured $length,
        float|Measured $n,
        float|Measured $entranceLoss,
    ): self {
        return new self([
            'barrel' => 0, 'diameter' => $diameter, 'length' => $length,
            'n' => $n, 'entrance_loss' => $entranceLoss,
        ]);
    }

    public static function box(
        float|Measured $span,
        float|Measured $rise,
        float|Measured $length,
        float|Measured $n,
        float|Measured $entranceLoss,
    ): self {
        return new self([
            'barrel' => 1, 'span' => $span, 'rise' => $rise, 'length' => $length,
            'n' => $n, 'entrance_loss' => $entranceLoss,
        ]);
    }

    /** @return array<string, float|Measured|int> the C field names and values */
    public function fields(): array
    {
        return $this->values;
    }
}
