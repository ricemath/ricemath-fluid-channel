package com.ricemath.fluidchannel;

/**
 * Open-channel hydraulics: one method for each function of the C library.
 *
 * <p>Each function has a binary64 form (arguments of type {@code double}) and a binary32 form
 * (arguments of type {@code float}). Use one consistent set of units in each call.
 * Each method throws {@link FluidChannelException} when the library rejects an input.</p>
 */
public final class FluidChannel {
    private FluidChannel() {
    }

    /**
     * Returns the version of the C library.
     *
     * @return the version text
     */
    public static String version() {
        return Native.version();
    }

    /**
     * Manning discharge in volume per unit of time.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param n Manning roughness, above 0
     * @param slope bed slope, no unit
     * @param k unit factor of the Manning equation (1 for SI)
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double manningDischarge(Section section, double depth, double n, double slope, double k) {
        return Native.call(false, "manning_discharge", new NativeStruct[] {section}, new double[] {depth, n, slope, k}, -1);
    }

    /**
     * Manning discharge in volume per unit of time. Binary32 form.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param n Manning roughness, above 0
     * @param slope bed slope, no unit
     * @param k unit factor of the Manning equation (1 for SI)
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float manningDischarge(Section section, float depth, float n, float slope, float k) {
        return (float) Native.call(true, "manning_discharge", new NativeStruct[] {section}, new double[] {depth, n, slope, k}, -1);
    }

    /**
     * Chezy discharge in volume per unit of time.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param c Chezy coefficient
     * @param slope bed slope, no unit
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double chezyDischarge(Section section, double depth, double c, double slope) {
        return Native.call(false, "chezy_discharge", new NativeStruct[] {section}, new double[] {depth, c, slope}, -1);
    }

    /**
     * Chezy discharge in volume per unit of time. Binary32 form.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param c Chezy coefficient
     * @param slope bed slope, no unit
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float chezyDischarge(Section section, float depth, float c, float slope) {
        return (float) Native.call(true, "chezy_discharge", new NativeStruct[] {section}, new double[] {depth, c, slope}, -1);
    }

    /**
     * Dimensionless critical bed slope.
     *
     * @param section the channel shape
     * @param discharge discharge, in volume per unit of time
     * @param n Manning roughness, above 0
     * @param k unit factor of the Manning equation (1 for SI)
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double criticalSlope(Section section, double discharge, double n, double k, double g) {
        return Native.call(false, "critical_slope", new NativeStruct[] {section}, new double[] {discharge, n, k, g}, -1);
    }

    /**
     * Dimensionless critical bed slope. Binary32 form.
     *
     * @param section the channel shape
     * @param discharge discharge, in volume per unit of time
     * @param n Manning roughness, above 0
     * @param k unit factor of the Manning equation (1 for SI)
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float criticalSlope(Section section, float discharge, float n, float k, float g) {
        return (float) Native.call(true, "critical_slope", new NativeStruct[] {section}, new double[] {discharge, n, k, g}, -1);
    }

    /**
     * Manning normal depth in length units.
     *
     * @param section the channel shape
     * @param discharge discharge, in volume per unit of time
     * @param n Manning roughness, above 0
     * @param slope bed slope, no unit
     * @param k unit factor of the Manning equation (1 for SI)
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double normalDepth(Section section, double discharge, double n, double slope, double k) {
        return Native.call(false, "normal_depth", new NativeStruct[] {section}, new double[] {discharge, n, slope, k}, -1);
    }

    /**
     * Manning normal depth in length units. Binary32 form.
     *
     * @param section the channel shape
     * @param discharge discharge, in volume per unit of time
     * @param n Manning roughness, above 0
     * @param slope bed slope, no unit
     * @param k unit factor of the Manning equation (1 for SI)
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float normalDepth(Section section, float discharge, float n, float slope, float k) {
        return (float) Native.call(true, "normal_depth", new NativeStruct[] {section}, new double[] {discharge, n, slope, k}, -1);
    }

    /**
     * Chezy normal depth in length units.
     *
     * @param section the channel shape
     * @param discharge discharge, in volume per unit of time
     * @param c Chezy coefficient
     * @param slope bed slope, no unit
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double chezyNormalDepth(Section section, double discharge, double c, double slope) {
        return Native.call(false, "chezy_normal_depth", new NativeStruct[] {section}, new double[] {discharge, c, slope}, -1);
    }

    /**
     * Chezy normal depth in length units. Binary32 form.
     *
     * @param section the channel shape
     * @param discharge discharge, in volume per unit of time
     * @param c Chezy coefficient
     * @param slope bed slope, no unit
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float chezyNormalDepth(Section section, float discharge, float c, float slope) {
        return (float) Native.call(true, "chezy_normal_depth", new NativeStruct[] {section}, new double[] {discharge, c, slope}, -1);
    }

    /**
     * Dimensionless Manning friction slope.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param discharge discharge, in volume per unit of time
     * @param n Manning roughness, above 0
     * @param k unit factor of the Manning equation (1 for SI)
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double frictionSlope(Section section, double depth, double discharge, double n, double k) {
        return Native.call(false, "friction_slope", new NativeStruct[] {section}, new double[] {depth, discharge, n, k}, -1);
    }

    /**
     * Dimensionless Manning friction slope. Binary32 form.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param discharge discharge, in volume per unit of time
     * @param n Manning roughness, above 0
     * @param k unit factor of the Manning equation (1 for SI)
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float frictionSlope(Section section, float depth, float discharge, float n, float k) {
        return (float) Native.call(true, "friction_slope", new NativeStruct[] {section}, new double[] {depth, discharge, n, k}, -1);
    }

    /**
     * Dimensionless depth gradient along the flow.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param discharge discharge, in volume per unit of time
     * @param n Manning roughness, above 0
     * @param slope bed slope, no unit
     * @param k unit factor of the Manning equation (1 for SI)
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double gvfSlope(Section section, double depth, double discharge, double n, double slope, double k, double g) {
        return Native.call(false, "gvf_slope", new NativeStruct[] {section}, new double[] {depth, discharge, n, slope, k, g}, -1);
    }

    /**
     * Dimensionless depth gradient along the flow. Binary32 form.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param discharge discharge, in volume per unit of time
     * @param n Manning roughness, above 0
     * @param slope bed slope, no unit
     * @param k unit factor of the Manning equation (1 for SI)
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float gvfSlope(Section section, float depth, float discharge, float n, float slope, float k, float g) {
        return (float) Native.call(true, "gvf_slope", new NativeStruct[] {section}, new double[] {depth, discharge, n, slope, k, g}, -1);
    }

    /**
     * Standard-step depth in length units.
     *
     * @param section the channel shape
     * @param reach the reach data: discharge, roughness, slope, unit factor and gravity
     * @param depth water depth, in length units
     * @param dx distance to the next station, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double standardStepDepth(Section section, Reach reach, double depth, double dx) {
        return Native.call(false, "standard_step_depth", new NativeStruct[] {section, reach}, new double[] {depth, dx}, -1);
    }

    /**
     * Standard-step depth in length units. Binary32 form.
     *
     * @param section the channel shape
     * @param reach the reach data: discharge, roughness, slope, unit factor and gravity
     * @param depth water depth, in length units
     * @param dx distance to the next station, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float standardStepDepth(Section section, Reach reach, float depth, float dx) {
        return (float) Native.call(true, "standard_step_depth", new NativeStruct[] {section, reach}, new double[] {depth, dx}, -1);
    }

    /**
     * Direct-step profile length in length units.
     *
     * @param section the channel shape
     * @param reach the reach data: discharge, roughness, slope, unit factor and gravity
     * @param depthStart start depth, in length units
     * @param depthEnd end depth, in length units
     * @param steps number of equal depth steps, at least 1
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double directStepLength(Section section, Reach reach, double depthStart, double depthEnd, int steps) {
        return Native.call(false, "direct_step_length", new NativeStruct[] {section, reach}, new double[] {depthStart, depthEnd}, steps);
    }

    /**
     * Direct-step profile length in length units. Binary32 form.
     *
     * @param section the channel shape
     * @param reach the reach data: discharge, roughness, slope, unit factor and gravity
     * @param depthStart start depth, in length units
     * @param depthEnd end depth, in length units
     * @param steps number of equal depth steps, at least 1
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float directStepLength(Section section, Reach reach, float depthStart, float depthEnd, int steps) {
        return (float) Native.call(true, "direct_step_length", new NativeStruct[] {section, reach}, new double[] {depthStart, depthEnd}, steps);
    }

    /**
     * Full-barrel culvert head loss in length units.
     *
     * @param culvert the culvert
     * @param discharge discharge, in volume per unit of time
     * @param k unit factor of the Manning equation (1 for SI)
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double culvertFullFlowLoss(Culvert culvert, double discharge, double k, double g) {
        return Native.call(false, "culvert_full_flow_loss", new NativeStruct[] {culvert}, new double[] {discharge, k, g}, -1);
    }

    /**
     * Full-barrel culvert head loss in length units. Binary32 form.
     *
     * @param culvert the culvert
     * @param discharge discharge, in volume per unit of time
     * @param k unit factor of the Manning equation (1 for SI)
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float culvertFullFlowLoss(Culvert culvert, float discharge, float k, float g) {
        return (float) Native.call(true, "culvert_full_flow_loss", new NativeStruct[] {culvert}, new double[] {discharge, k, g}, -1);
    }

    /**
     * Outlet-control headwater in length units above the inlet invert.
     *
     * @param culvert the culvert
     * @param discharge discharge, in volume per unit of time
     * @param k unit factor of the Manning equation (1 for SI)
     * @param g gravity, in length per time squared
     * @param outletDepth water depth at the outlet, in length units
     * @param slope bed slope, no unit
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double culvertOutletControlHeadwater(Culvert culvert, double discharge, double k, double g, double outletDepth, double slope) {
        return Native.call(false, "culvert_outlet_control_headwater", new NativeStruct[] {culvert}, new double[] {discharge, k, g, outletDepth, slope}, -1);
    }

    /**
     * Outlet-control headwater in length units above the inlet invert. Binary32 form.
     *
     * @param culvert the culvert
     * @param discharge discharge, in volume per unit of time
     * @param k unit factor of the Manning equation (1 for SI)
     * @param g gravity, in length per time squared
     * @param outletDepth water depth at the outlet, in length units
     * @param slope bed slope, no unit
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float culvertOutletControlHeadwater(Culvert culvert, float discharge, float k, float g, float outletDepth, float slope) {
        return (float) Native.call(true, "culvert_outlet_control_headwater", new NativeStruct[] {culvert}, new double[] {discharge, k, g, outletDepth, slope}, -1);
    }

    /**
     * Flow area in squared length units.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double flowArea(Section section, double depth) {
        return Native.call(false, "flow_area", new NativeStruct[] {section}, new double[] {depth}, -1);
    }

    /**
     * Flow area in squared length units. Binary32 form.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float flowArea(Section section, float depth) {
        return (float) Native.call(true, "flow_area", new NativeStruct[] {section}, new double[] {depth}, -1);
    }

    /**
     * Wetted perimeter in length units.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double wettedPerimeter(Section section, double depth) {
        return Native.call(false, "wetted_perimeter", new NativeStruct[] {section}, new double[] {depth}, -1);
    }

    /**
     * Wetted perimeter in length units. Binary32 form.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float wettedPerimeter(Section section, float depth) {
        return (float) Native.call(true, "wetted_perimeter", new NativeStruct[] {section}, new double[] {depth}, -1);
    }

    /**
     * Top width in length units.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double topWidth(Section section, double depth) {
        return Native.call(false, "top_width", new NativeStruct[] {section}, new double[] {depth}, -1);
    }

    /**
     * Top width in length units. Binary32 form.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float topWidth(Section section, float depth) {
        return (float) Native.call(true, "top_width", new NativeStruct[] {section}, new double[] {depth}, -1);
    }

    /**
     * Hydraulic radius in length units.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double hydraulicRadius(Section section, double depth) {
        return Native.call(false, "hydraulic_radius", new NativeStruct[] {section}, new double[] {depth}, -1);
    }

    /**
     * Hydraulic radius in length units. Binary32 form.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float hydraulicRadius(Section section, float depth) {
        return (float) Native.call(true, "hydraulic_radius", new NativeStruct[] {section}, new double[] {depth}, -1);
    }

    /**
     * Centroid depth in length units.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double centroidDepth(Section section, double depth) {
        return Native.call(false, "centroid_depth", new NativeStruct[] {section}, new double[] {depth}, -1);
    }

    /**
     * Centroid depth in length units. Binary32 form.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float centroidDepth(Section section, float depth) {
        return (float) Native.call(true, "centroid_depth", new NativeStruct[] {section}, new double[] {depth}, -1);
    }

    /**
     * Dimensionless Froude number.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param discharge discharge, in volume per unit of time
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double froudeNumber(Section section, double depth, double discharge, double g) {
        return Native.call(false, "froude_number", new NativeStruct[] {section}, new double[] {depth, discharge, g}, -1);
    }

    /**
     * Dimensionless Froude number. Binary32 form.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param discharge discharge, in volume per unit of time
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float froudeNumber(Section section, float depth, float discharge, float g) {
        return (float) Native.call(true, "froude_number", new NativeStruct[] {section}, new double[] {depth, discharge, g}, -1);
    }

    /**
     * Critical depth in length units.
     *
     * @param section the channel shape
     * @param discharge discharge, in volume per unit of time
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double criticalDepth(Section section, double discharge, double g) {
        return Native.call(false, "critical_depth", new NativeStruct[] {section}, new double[] {discharge, g}, -1);
    }

    /**
     * Critical depth in length units. Binary32 form.
     *
     * @param section the channel shape
     * @param discharge discharge, in volume per unit of time
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float criticalDepth(Section section, float discharge, float g) {
        return (float) Native.call(true, "critical_depth", new NativeStruct[] {section}, new double[] {discharge, g}, -1);
    }

    /**
     * Specific energy in length units.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param discharge discharge, in volume per unit of time
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double specificEnergy(Section section, double depth, double discharge, double g) {
        return Native.call(false, "specific_energy", new NativeStruct[] {section}, new double[] {depth, discharge, g}, -1);
    }

    /**
     * Specific energy in length units. Binary32 form.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param discharge discharge, in volume per unit of time
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float specificEnergy(Section section, float depth, float discharge, float g) {
        return (float) Native.call(true, "specific_energy", new NativeStruct[] {section}, new double[] {depth, discharge, g}, -1);
    }

    /**
     * Alternate depth in length units.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param discharge discharge, in volume per unit of time
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double alternateDepth(Section section, double depth, double discharge, double g) {
        return Native.call(false, "alternate_depth", new NativeStruct[] {section}, new double[] {depth, discharge, g}, -1);
    }

    /**
     * Alternate depth in length units. Binary32 form.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param discharge discharge, in volume per unit of time
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float alternateDepth(Section section, float depth, float discharge, float g) {
        return (float) Native.call(true, "alternate_depth", new NativeStruct[] {section}, new double[] {depth, discharge, g}, -1);
    }

    /**
     * Specific force in cubed length units.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param discharge discharge, in volume per unit of time
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double specificForce(Section section, double depth, double discharge, double g) {
        return Native.call(false, "specific_force", new NativeStruct[] {section}, new double[] {depth, discharge, g}, -1);
    }

    /**
     * Specific force in cubed length units. Binary32 form.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param discharge discharge, in volume per unit of time
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float specificForce(Section section, float depth, float discharge, float g) {
        return (float) Native.call(true, "specific_force", new NativeStruct[] {section}, new double[] {depth, discharge, g}, -1);
    }

    /**
     * Sequent depth in length units.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param discharge discharge, in volume per unit of time
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double sequentDepth(Section section, double depth, double discharge, double g) {
        return Native.call(false, "sequent_depth", new NativeStruct[] {section}, new double[] {depth, discharge, g}, -1);
    }

    /**
     * Sequent depth in length units. Binary32 form.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param discharge discharge, in volume per unit of time
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float sequentDepth(Section section, float depth, float discharge, float g) {
        return (float) Native.call(true, "sequent_depth", new NativeStruct[] {section}, new double[] {depth, discharge, g}, -1);
    }

    /**
     * Jump head loss in length units.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param discharge discharge, in volume per unit of time
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double jumpHeadLoss(Section section, double depth, double discharge, double g) {
        return Native.call(false, "jump_head_loss", new NativeStruct[] {section}, new double[] {depth, discharge, g}, -1);
    }

    /**
     * Jump head loss in length units. Binary32 form.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param discharge discharge, in volume per unit of time
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float jumpHeadLoss(Section section, float depth, float discharge, float g) {
        return (float) Native.call(true, "jump_head_loss", new NativeStruct[] {section}, new double[] {depth, discharge, g}, -1);
    }

    /**
     * Rectangular weir discharge in cubed length units per time.
     *
     * @param width width, in length units
     * @param head head over the crest, in length units
     * @param cd discharge coefficient, above 0
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double rectangularWeirDischarge(double width, double head, double cd, double g) {
        return Native.call(false, "rectangular_weir_discharge", new NativeStruct[] {}, new double[] {width, head, cd, g}, -1);
    }

    /**
     * Rectangular weir discharge in cubed length units per time. Binary32 form.
     *
     * @param width width, in length units
     * @param head head over the crest, in length units
     * @param cd discharge coefficient, above 0
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float rectangularWeirDischarge(float width, float head, float cd, float g) {
        return (float) Native.call(true, "rectangular_weir_discharge", new NativeStruct[] {}, new double[] {width, head, cd, g}, -1);
    }

    /**
     * V-notch weir discharge in cubed length units per time.
     *
     * @param angle full notch angle, in radians
     * @param head head over the crest, in length units
     * @param cd discharge coefficient, above 0
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double vNotchWeirDischarge(double angle, double head, double cd, double g) {
        return Native.call(false, "v_notch_weir_discharge", new NativeStruct[] {}, new double[] {angle, head, cd, g}, -1);
    }

    /**
     * V-notch weir discharge in cubed length units per time. Binary32 form.
     *
     * @param angle full notch angle, in radians
     * @param head head over the crest, in length units
     * @param cd discharge coefficient, above 0
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float vNotchWeirDischarge(float angle, float head, float cd, float g) {
        return (float) Native.call(true, "v_notch_weir_discharge", new NativeStruct[] {}, new double[] {angle, head, cd, g}, -1);
    }

    /**
     * Broad-crested weir discharge in cubed length units per time.
     *
     * @param width width, in length units
     * @param head head over the crest, in length units
     * @param cd discharge coefficient, above 0
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double broadCrestedWeirDischarge(double width, double head, double cd, double g) {
        return Native.call(false, "broad_crested_weir_discharge", new NativeStruct[] {}, new double[] {width, head, cd, g}, -1);
    }

    /**
     * Broad-crested weir discharge in cubed length units per time. Binary32 form.
     *
     * @param width width, in length units
     * @param head head over the crest, in length units
     * @param cd discharge coefficient, above 0
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float broadCrestedWeirDischarge(float width, float head, float cd, float g) {
        return (float) Native.call(true, "broad_crested_weir_discharge", new NativeStruct[] {}, new double[] {width, head, cd, g}, -1);
    }

    /**
     * Rectangular weir head in length units.
     *
     * @param width width, in length units
     * @param discharge discharge, in volume per unit of time
     * @param cd discharge coefficient, above 0
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double rectangularWeirHead(double width, double discharge, double cd, double g) {
        return Native.call(false, "rectangular_weir_head", new NativeStruct[] {}, new double[] {width, discharge, cd, g}, -1);
    }

    /**
     * Rectangular weir head in length units. Binary32 form.
     *
     * @param width width, in length units
     * @param discharge discharge, in volume per unit of time
     * @param cd discharge coefficient, above 0
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float rectangularWeirHead(float width, float discharge, float cd, float g) {
        return (float) Native.call(true, "rectangular_weir_head", new NativeStruct[] {}, new double[] {width, discharge, cd, g}, -1);
    }

    /**
     * Full-barrel discharge in volume per unit of time.
     *
     * @param culvert the culvert
     * @param loss head loss, in length units
     * @param k unit factor of the Manning equation (1 for SI)
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double culvertFullFlowDischarge(Culvert culvert, double loss, double k, double g) {
        return Native.call(false, "culvert_full_flow_discharge", new NativeStruct[] {culvert}, new double[] {loss, k, g}, -1);
    }

    /**
     * Full-barrel discharge in volume per unit of time. Binary32 form.
     *
     * @param culvert the culvert
     * @param loss head loss, in length units
     * @param k unit factor of the Manning equation (1 for SI)
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float culvertFullFlowDischarge(Culvert culvert, float loss, float k, float g) {
        return (float) Native.call(true, "culvert_full_flow_discharge", new NativeStruct[] {culvert}, new double[] {loss, k, g}, -1);
    }

    /**
     * Outlet-control discharge in volume per unit of time.
     *
     * @param culvert the culvert
     * @param headwater headwater depth above the inlet invert, in length units
     * @param k unit factor of the Manning equation (1 for SI)
     * @param g gravity, in length per time squared
     * @param outletDepth water depth at the outlet, in length units
     * @param slope bed slope, no unit
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double culvertOutletControlDischarge(Culvert culvert, double headwater, double k, double g, double outletDepth, double slope) {
        return Native.call(false, "culvert_outlet_control_discharge", new NativeStruct[] {culvert}, new double[] {headwater, k, g, outletDepth, slope}, -1);
    }

    /**
     * Outlet-control discharge in volume per unit of time. Binary32 form.
     *
     * @param culvert the culvert
     * @param headwater headwater depth above the inlet invert, in length units
     * @param k unit factor of the Manning equation (1 for SI)
     * @param g gravity, in length per time squared
     * @param outletDepth water depth at the outlet, in length units
     * @param slope bed slope, no unit
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float culvertOutletControlDischarge(Culvert culvert, float headwater, float k, float g, float outletDepth, float slope) {
        return (float) Native.call(true, "culvert_outlet_control_discharge", new NativeStruct[] {culvert}, new double[] {headwater, k, g, outletDepth, slope}, -1);
    }

    /**
     * Minimum specific energy in length units.
     *
     * @param section the channel shape
     * @param discharge discharge, in volume per unit of time
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double minimumSpecificEnergy(Section section, double discharge, double g) {
        return Native.call(false, "minimum_specific_energy", new NativeStruct[] {section}, new double[] {discharge, g}, -1);
    }

    /**
     * Minimum specific energy in length units. Binary32 form.
     *
     * @param section the channel shape
     * @param discharge discharge, in volume per unit of time
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float minimumSpecificEnergy(Section section, float discharge, float g) {
        return (float) Native.call(true, "minimum_specific_energy", new NativeStruct[] {section}, new double[] {discharge, g}, -1);
    }

    /**
     * Discharge at a given depth and energy.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param energy specific energy, in length units
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double energyDischarge(Section section, double depth, double energy, double g) {
        return Native.call(false, "energy_discharge", new NativeStruct[] {section}, new double[] {depth, energy, g}, -1);
    }

    /**
     * Discharge at a given depth and energy. Binary32 form.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param energy specific energy, in length units
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float energyDischarge(Section section, float depth, float energy, float g) {
        return (float) Native.call(true, "energy_discharge", new NativeStruct[] {section}, new double[] {depth, energy, g}, -1);
    }

    /**
     * Maximum discharge at a given energy.
     *
     * @param section the channel shape
     * @param energy specific energy, in length units
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double maxDischargeAtEnergy(Section section, double energy, double g) {
        return Native.call(false, "max_discharge_at_energy", new NativeStruct[] {section}, new double[] {energy, g}, -1);
    }

    /**
     * Maximum discharge at a given energy. Binary32 form.
     *
     * @param section the channel shape
     * @param energy specific energy, in length units
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float maxDischargeAtEnergy(Section section, float energy, float g) {
        return (float) Native.call(true, "max_discharge_at_energy", new NativeStruct[] {section}, new double[] {energy, g}, -1);
    }

    /**
     * Profile class of the water surface.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param discharge discharge, in volume per unit of time
     * @param n Manning roughness, above 0
     * @param slope bed slope, no unit
     * @param k unit factor of the Manning equation (1 for SI)
     * @param g gravity, in length per time squared
     * @return the profile class
     * @throws FluidChannelException when the library rejects an input
     */
    public static ProfileClass profileClass(Section section, double depth, double discharge, double n, double slope, double k, double g) {
        return ProfileClass.of((int) Native.call(false, "profile_class", new NativeStruct[] {section}, new double[] {depth, discharge, n, slope, k, g}, -1));
    }

    /**
     * Profile class of the water surface. Binary32 form.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param discharge discharge, in volume per unit of time
     * @param n Manning roughness, above 0
     * @param slope bed slope, no unit
     * @param k unit factor of the Manning equation (1 for SI)
     * @param g gravity, in length per time squared
     * @return the profile class
     * @throws FluidChannelException when the library rejects an input
     */
    public static ProfileClass profileClass(Section section, float depth, float discharge, float n, float slope, float k, float g) {
        return ProfileClass.of((int) Native.call(true, "profile_class", new NativeStruct[] {section}, new double[] {depth, discharge, n, slope, k, g}, -1));
    }

    /**
     * Depths at the caller stations.
     *
     * @param section the channel shape
     * @param reach the reach data: discharge, roughness, slope, unit factor and gravity
     * @param depth water depth, in length units
     * @param stations stations along the channel, in length units
     * @return the depths at the stations
     * @throws FluidChannelException when the library rejects an input
     */
    public static double[] standardStepProfile(Section section, Reach reach, double depth, double[] stations) {
        return Native.profile(false, new NativeStruct[] {section, reach}, depth, stations);
    }

    /**
     * Depths at the caller stations. Binary32 form.
     *
     * @param section the channel shape
     * @param reach the reach data: discharge, roughness, slope, unit factor and gravity
     * @param depth water depth, in length units
     * @param stations stations along the channel, in length units
     * @return the depths at the stations
     * @throws FluidChannelException when the library rejects an input
     */
    public static float[] standardStepProfile(Section section, Reach reach, float depth, float[] stations) {
        return Native.narrow(Native.profile(true, new NativeStruct[] {section, reach}, depth, Native.widen(stations)));
    }

    /**
     * Manning roughness.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param discharge discharge, in volume per unit of time
     * @param slope bed slope, no unit
     * @param k unit factor of the Manning equation (1 for SI)
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double manningRoughness(Section section, double depth, double discharge, double slope, double k) {
        return Native.call(false, "manning_roughness", new NativeStruct[] {section}, new double[] {depth, discharge, slope, k}, -1);
    }

    /**
     * Manning roughness. Binary32 form.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param discharge discharge, in volume per unit of time
     * @param slope bed slope, no unit
     * @param k unit factor of the Manning equation (1 for SI)
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float manningRoughness(Section section, float depth, float discharge, float slope, float k) {
        return (float) Native.call(true, "manning_roughness", new NativeStruct[] {section}, new double[] {depth, discharge, slope, k}, -1);
    }

    /**
     * Chezy coefficient.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param discharge discharge, in volume per unit of time
     * @param slope bed slope, no unit
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double chezyCoefficient(Section section, double depth, double discharge, double slope) {
        return Native.call(false, "chezy_coefficient", new NativeStruct[] {section}, new double[] {depth, discharge, slope}, -1);
    }

    /**
     * Chezy coefficient. Binary32 form.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param discharge discharge, in volume per unit of time
     * @param slope bed slope, no unit
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float chezyCoefficient(Section section, float depth, float discharge, float slope) {
        return (float) Native.call(true, "chezy_coefficient", new NativeStruct[] {section}, new double[] {depth, discharge, slope}, -1);
    }

    /**
     * Mean boundary shear stress.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param slope bed slope, no unit
     * @param density fluid density, in mass per volume
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double meanBoundaryShearStress(Section section, double depth, double slope, double density, double g) {
        return Native.call(false, "mean_boundary_shear_stress", new NativeStruct[] {section}, new double[] {depth, slope, density, g}, -1);
    }

    /**
     * Mean boundary shear stress. Binary32 form.
     *
     * @param section the channel shape
     * @param depth water depth, in length units
     * @param slope bed slope, no unit
     * @param density fluid density, in mass per volume
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float meanBoundaryShearStress(Section section, float depth, float slope, float density, float g) {
        return (float) Native.call(true, "mean_boundary_shear_stress", new NativeStruct[] {section}, new double[] {depth, slope, density, g}, -1);
    }

    /**
     * Trapezoidal weir discharge.
     *
     * @param width width, in length units
     * @param sideSlope side slope, horizontal per vertical
     * @param head head over the crest, in length units
     * @param cd discharge coefficient, above 0
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double trapezoidalWeirDischarge(double width, double sideSlope, double head, double cd, double g) {
        return Native.call(false, "trapezoidal_weir_discharge", new NativeStruct[] {}, new double[] {width, sideSlope, head, cd, g}, -1);
    }

    /**
     * Trapezoidal weir discharge. Binary32 form.
     *
     * @param width width, in length units
     * @param sideSlope side slope, horizontal per vertical
     * @param head head over the crest, in length units
     * @param cd discharge coefficient, above 0
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float trapezoidalWeirDischarge(float width, float sideSlope, float head, float cd, float g) {
        return (float) Native.call(true, "trapezoidal_weir_discharge", new NativeStruct[] {}, new double[] {width, sideSlope, head, cd, g}, -1);
    }

    /**
     * Trapezoidal weir head.
     *
     * @param width width, in length units
     * @param sideSlope side slope, horizontal per vertical
     * @param discharge discharge, in volume per unit of time
     * @param cd discharge coefficient, above 0
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double trapezoidalWeirHead(double width, double sideSlope, double discharge, double cd, double g) {
        return Native.call(false, "trapezoidal_weir_head", new NativeStruct[] {}, new double[] {width, sideSlope, discharge, cd, g}, -1);
    }

    /**
     * Trapezoidal weir head. Binary32 form.
     *
     * @param width width, in length units
     * @param sideSlope side slope, horizontal per vertical
     * @param discharge discharge, in volume per unit of time
     * @param cd discharge coefficient, above 0
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float trapezoidalWeirHead(float width, float sideSlope, float discharge, float cd, float g) {
        return (float) Native.call(true, "trapezoidal_weir_head", new NativeStruct[] {}, new double[] {width, sideSlope, discharge, cd, g}, -1);
    }

    /**
     * V-notch weir head.
     *
     * @param angle full notch angle, in radians
     * @param discharge discharge, in volume per unit of time
     * @param cd discharge coefficient, above 0
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double vNotchWeirHead(double angle, double discharge, double cd, double g) {
        return Native.call(false, "v_notch_weir_head", new NativeStruct[] {}, new double[] {angle, discharge, cd, g}, -1);
    }

    /**
     * V-notch weir head. Binary32 form.
     *
     * @param angle full notch angle, in radians
     * @param discharge discharge, in volume per unit of time
     * @param cd discharge coefficient, above 0
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float vNotchWeirHead(float angle, float discharge, float cd, float g) {
        return (float) Native.call(true, "v_notch_weir_head", new NativeStruct[] {}, new double[] {angle, discharge, cd, g}, -1);
    }
}
