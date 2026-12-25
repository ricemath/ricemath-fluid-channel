# Methods: section

All five functions read one geometry of the section at a depth `y` (checks: the section dimensions are finite and above 0, `side_slope` 0 or more for a trapezoid and above 0 for a triangle, `y` finite and above 0, and at most the diameter for a circle).

| Section | Area `A` | Perimeter `P` | Top width `T` | First moment `A ybar` |
|---|---|---|---|---|
| Rectangle (width `b`) | `b y` | `b + 2 y` | `b` | `A y / 2` |
| Trapezoid (`b`, slope `z`) | `(b + z y) y` | `b + 2 y sqrt(1 + z^2)` | `b + 2 z y` | `A y (3 b + 2 z y) / (6 (b + z y))` |
| Triangle (`z`) | `z y^2` | `2 y sqrt(1 + z^2)` | `2 z y` | `A y / 3` |
| Circle (diameter `D`) | `(D/2)^2 (phi - sin phi cos phi)` | `D phi` | `2 sqrt(y (D - y))` | the segment moment from the circle code |

For the circle `cos phi = 1 - 2 y / D`; the code uses a series for small `phi` (below 1) to keep the digits.

## flow_area

Calculates: the wet cross-section area `A` (length squared). Steps: the `A` column of the table.

Definition: the area of the wet part of the shape (a rectangle, a trapezoid, a triangle, or a circular segment).

## wetted_perimeter

Calculates: the length `P` of the wall in contact with water. Steps: the `P` column of the table. The free surface is not counted.

Definition: the length of the wet boundary of the shape.

## top_width

Calculates: the width `T` of the water surface. Steps: the `T` column of the table.

Definition: the width of the shape at the water level.

## hydraulic_radius

Calculates: `R = A / P` (length). Steps: the geometry gives `A` and `P`; the result is `A / P`.

Definition: the hydraulic radius is the area divided by the wetted perimeter.

## centroid_depth

Calculates: the depth of the centroid of the wet area below the water surface, `ybar = (A ybar) / A`. Steps: the first moment of the table divided by `A`.

Definition: the first moment of the wet area about the surface divided by the area; the first-moment formulas of the table are the integrals of the width times the depth below the surface.
