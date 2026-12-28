// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
@file:JvmName("Support")

package com.ricemath.fluidchannel.kotlin

import com.ricemath.fluidchannel.Culvert
import com.ricemath.fluidchannel.Measured
import com.ricemath.fluidchannel.MeasuredCulvert
import com.ricemath.fluidchannel.MeasuredReach
import com.ricemath.fluidchannel.MeasuredSection
import com.ricemath.fluidchannel.Reach
import com.ricemath.fluidchannel.Section
import com.ricemath.fluidchannel.UncertainResult

/**
 * A result with a standard deviation.
 *
 * @property value the result
 * @property stdDev the standard deviation of the result
 * @property gradient the derivative of the result with respect to each input
 * @property warnings the notes of the library, for example `near_limit` with an input name
 */
data class Reading(
    val value: Double,
    val stdDev: Double,
    val gradient: List<Double>,
    val warnings: List<String>,
)

/**
 * Reads the fields of an uncertain result.
 *
 * @return the reading
 * @throws com.ricemath.fluidchannel.FluidChannelException when the library has no result
 */
fun UncertainResult.reading(): Reading =
    Reading(value(), stdDev(), gradient().toList(), warnings())

/**
 * Makes a number with a standard deviation.
 *
 * @param value the number
 * @param stdDev the standard deviation, 0 or more
 * @return the measured number
 */
fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)

/**
 * Makes a rectangular section.
 *
 * @param width the bottom width, in length units
 * @return the section
 */
fun rectangle(width: Double): Section = Section.rectangle(width)

/**
 * Makes a trapezoidal section.
 *
 * @param bottomWidth the bottom width, in length units
 * @param sideSlope the horizontal run for one unit of rise, no unit
 * @return the section
 */
fun trapezoid(bottomWidth: Double, sideSlope: Double): Section =
    Section.trapezoid(bottomWidth, sideSlope)

/**
 * Makes a triangular section.
 *
 * @param sideSlope the horizontal run for one unit of rise, no unit
 * @return the section
 */
fun triangle(sideSlope: Double): Section = Section.triangle(sideSlope)

/**
 * Makes a circular section.
 *
 * @param diameter the diameter, in length units
 * @return the section
 */
fun circle(diameter: Double): Section = Section.circle(diameter)

/**
 * Makes a reach for the standard step method.
 *
 * @param discharge the discharge, in volume per time
 * @param n the Manning roughness
 * @param slope the bed slope
 * @param k the unit factor of the Manning equation (1 for SI)
 * @param g the gravity, in length per time squared
 * @return the reach
 */
fun reach(
    discharge: Double,
    n: Double,
    slope: Double,
    k: Double = 1.0,
    g: Double = GRAVITY_SI,
): Reach = Reach(discharge, n, slope, k, g)

/**
 * Makes a circular culvert.
 *
 * @param diameter the barrel diameter
 * @param length the barrel length
 * @param n the Manning roughness
 * @param entranceLoss the entrance loss coefficient
 * @return the culvert
 */
fun circularCulvert(diameter: Double, length: Double, n: Double, entranceLoss: Double): Culvert =
    Culvert.circular(diameter, length, n, entranceLoss)

/**
 * Makes a box culvert.
 *
 * @param span the barrel width
 * @param rise the barrel height
 * @param length the barrel length
 * @param n the Manning roughness
 * @param entranceLoss the entrance loss coefficient
 * @return the culvert
 */
fun boxCulvert(
    span: Double,
    rise: Double,
    length: Double,
    n: Double,
    entranceLoss: Double,
): Culvert =
    Culvert.box(span, rise, length, n, entranceLoss)

/**
 * Makes a rectangular section of measured numbers.
 *
 * @param width the measured bottom width
 * @return the measured section
 */
fun measuredRectangle(width: Measured): MeasuredSection = MeasuredSection.rectangle(width)

/**
 * Makes a trapezoidal section of measured numbers.
 *
 * @param bottomWidth the measured bottom width
 * @param sideSlope the measured side slope
 * @return the measured section
 */
fun measuredTrapezoid(bottomWidth: Measured, sideSlope: Measured): MeasuredSection =
    MeasuredSection.trapezoid(bottomWidth, sideSlope)

/**
 * Makes a triangular section of measured numbers.
 *
 * @param sideSlope the measured side slope
 * @return the measured section
 */
fun measuredTriangle(sideSlope: Measured): MeasuredSection = MeasuredSection.triangle(sideSlope)

/**
 * Makes a circular section of measured numbers.
 *
 * @param diameter the measured diameter
 * @return the measured section
 */
fun measuredCircle(diameter: Measured): MeasuredSection = MeasuredSection.circle(diameter)

/**
 * Makes a circular culvert of measured numbers.
 *
 * @param diameter the measured diameter
 * @param length the measured length
 * @param n the measured Manning roughness
 * @param entranceLoss the measured entrance loss coefficient
 * @return the measured culvert
 */
fun measuredCircularCulvert(
    diameter: Measured,
    length: Measured,
    n: Measured,
    entranceLoss: Measured,
): MeasuredCulvert = MeasuredCulvert.circular(diameter, length, n, entranceLoss)

/**
 * Makes a box culvert of measured numbers.
 *
 * @param span the measured width
 * @param rise the measured height
 * @param length the measured length
 * @param n the measured Manning roughness
 * @param entranceLoss the measured entrance loss coefficient
 * @return the measured culvert
 */
fun measuredBoxCulvert(
    span: Measured,
    rise: Measured,
    length: Measured,
    n: Measured,
    entranceLoss: Measured,
): MeasuredCulvert = MeasuredCulvert.box(span, rise, length, n, entranceLoss)

/**
 * Makes a reach of measured numbers.
 *
 * @param discharge the measured discharge
 * @param n the measured Manning roughness
 * @param slope the measured bed slope
 * @param k the measured unit factor (exactly 1 for SI by default)
 * @param g the measured gravity (exactly the standard value by default)
 * @return the measured reach
 */
fun measuredReach(
    discharge: Measured,
    n: Measured,
    slope: Measured,
    k: Measured = Measured.exact(1.0),
    g: Measured = Measured.exact(GRAVITY_SI),
): MeasuredReach = MeasuredReach(discharge, n, slope, k, g)

/** The standard gravity in SI units, in metres per second squared. */
const val GRAVITY_SI: Double = 9.80665
