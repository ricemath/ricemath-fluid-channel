<?php

declare(strict_types=1);

namespace RiceMath\FluidChannel;

/** The shape of a channel cross section. */
final readonly class Section
{
    /** @param array<string, float|Measured|int> $values */
    private function __construct(private array $values)
    {
    }

    public static function rectangle(float|Measured $width): self
    {
        return new self(['kind' => 0, 'width' => $width]);
    }

    public static function trapezoid(float|Measured $bottomWidth, float|Measured $sideSlope): self
    {
        return new self(['kind' => 1, 'bottom_width' => $bottomWidth, 'side_slope' => $sideSlope]);
    }

    public static function triangle(float|Measured $sideSlope): self
    {
        return new self(['kind' => 2, 'side_slope' => $sideSlope]);
    }

    public static function circle(float|Measured $diameter): self
    {
        return new self(['kind' => 3, 'diameter' => $diameter]);
    }

    /** @return array<string, float|Measured|int> the C field names and values */
    public function fields(): array
    {
        return $this->values;
    }
}
