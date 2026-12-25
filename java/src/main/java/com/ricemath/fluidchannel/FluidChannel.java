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

    /**
     * Shields parameter, no unit.
     *
     * @param shearStress bed shear stress, in force per area
     * @param sedimentDensity sediment grain density, in mass per volume
     * @param waterDensity water density, in mass per volume
     * @param grainDiameter grain diameter, in length units
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double shieldsParameter(double shearStress, double sedimentDensity, double waterDensity, double grainDiameter, double g) {
        return Native.call(false, "shields_parameter", new NativeStruct[] {}, new double[] {shearStress, sedimentDensity, waterDensity, grainDiameter, g}, -1);
    }

    /**
     * Shields parameter, no unit. Binary32 form.
     *
     * @param shearStress bed shear stress, in force per area
     * @param sedimentDensity sediment grain density, in mass per volume
     * @param waterDensity water density, in mass per volume
     * @param grainDiameter grain diameter, in length units
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float shieldsParameter(float shearStress, float sedimentDensity, float waterDensity, float grainDiameter, float g) {
        return (float) Native.call(true, "shields_parameter", new NativeStruct[] {}, new double[] {shearStress, sedimentDensity, waterDensity, grainDiameter, g}, -1);
    }

    /**
     * Critical bed shear stress in force per area.
     *
     * @param criticalShields critical Shields parameter, no unit
     * @param sedimentDensity sediment grain density, in mass per volume
     * @param waterDensity water density, in mass per volume
     * @param grainDiameter grain diameter, in length units
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double criticalShearStress(double criticalShields, double sedimentDensity, double waterDensity, double grainDiameter, double g) {
        return Native.call(false, "critical_shear_stress", new NativeStruct[] {}, new double[] {criticalShields, sedimentDensity, waterDensity, grainDiameter, g}, -1);
    }

    /**
     * Critical bed shear stress in force per area. Binary32 form.
     *
     * @param criticalShields critical Shields parameter, no unit
     * @param sedimentDensity sediment grain density, in mass per volume
     * @param waterDensity water density, in mass per volume
     * @param grainDiameter grain diameter, in length units
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float criticalShearStress(float criticalShields, float sedimentDensity, float waterDensity, float grainDiameter, float g) {
        return (float) Native.call(true, "critical_shear_stress", new NativeStruct[] {}, new double[] {criticalShields, sedimentDensity, waterDensity, grainDiameter, g}, -1);
    }

    /**
     * Meyer-Peter and Mueller bed-load rate, in volume per unit of time and width.
     *
     * @param shearStress bed shear stress, in force per area
     * @param criticalShields critical Shields parameter, no unit
     * @param sedimentDensity sediment grain density, in mass per volume
     * @param waterDensity water density, in mass per volume
     * @param grainDiameter grain diameter, in length units
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double bedloadMpm(double shearStress, double criticalShields, double sedimentDensity, double waterDensity, double grainDiameter, double g) {
        return Native.call(false, "bedload_mpm", new NativeStruct[] {}, new double[] {shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g}, -1);
    }

    /**
     * Meyer-Peter and Mueller bed-load rate, in volume per unit of time and width. Binary32 form.
     *
     * @param shearStress bed shear stress, in force per area
     * @param criticalShields critical Shields parameter, no unit
     * @param sedimentDensity sediment grain density, in mass per volume
     * @param waterDensity water density, in mass per volume
     * @param grainDiameter grain diameter, in length units
     * @param g gravity, in length per time squared
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float bedloadMpm(float shearStress, float criticalShields, float sedimentDensity, float waterDensity, float grainDiameter, float g) {
        return (float) Native.call(true, "bedload_mpm", new NativeStruct[] {}, new double[] {shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g}, -1);
    }

    /**
     * Engelund and Hansen bed-load rate, in volume per unit of time and width.
     *
     * @param shearStress bed shear stress, in force per area
     * @param criticalShields critical Shields parameter, no unit
     * @param sedimentDensity sediment grain density, in mass per volume
     * @param waterDensity water density, in mass per volume
     * @param grainDiameter grain diameter, in length units
     * @param g gravity, in length per time squared
     * @param viscosity kinematic viscosity, in length squared per time
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double bedloadEb(double shearStress, double criticalShields, double sedimentDensity, double waterDensity, double grainDiameter, double g, double viscosity) {
        return Native.call(false, "bedload_eb", new NativeStruct[] {}, new double[] {shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, viscosity}, -1);
    }

    /**
     * Engelund and Hansen bed-load rate, in volume per unit of time and width. Binary32 form.
     *
     * @param shearStress bed shear stress, in force per area
     * @param criticalShields critical Shields parameter, no unit
     * @param sedimentDensity sediment grain density, in mass per volume
     * @param waterDensity water density, in mass per volume
     * @param grainDiameter grain diameter, in length units
     * @param g gravity, in length per time squared
     * @param viscosity kinematic viscosity, in length squared per time
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float bedloadEb(float shearStress, float criticalShields, float sedimentDensity, float waterDensity, float grainDiameter, float g, float viscosity) {
        return (float) Native.call(true, "bedload_eb", new NativeStruct[] {}, new double[] {shearStress, criticalShields, sedimentDensity, waterDensity, grainDiameter, g, viscosity}, -1);
    }

    /**
     * Divided-channel conveyance of a compound section.
     *
     * @param bottomWidth bottom width of the main channel, in length units
     * @param sideSlope side slope of the main channel, no unit
     * @param bankHeight bank height, in length units
     * @param leftWidth width of the left plain, in length units
     * @param rightWidth width of the right plain, in length units
     * @param depth water depth, in length units
     * @param nMain Manning roughness of the main channel, above 0
     * @param nPlain Manning roughness of the plains, above 0
     * @param k unit factor of the Manning equation (1 for SI)
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double compoundConveyanceDcm(double bottomWidth, double sideSlope, double bankHeight, double leftWidth, double rightWidth, double depth, double nMain, double nPlain, double k) {
        return Native.call(false, "compound_conveyance_dcm", new NativeStruct[] {}, new double[] {bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, nMain, nPlain, k}, -1);
    }

    /**
     * Divided-channel conveyance of a compound section. Binary32 form.
     *
     * @param bottomWidth bottom width of the main channel, in length units
     * @param sideSlope side slope of the main channel, no unit
     * @param bankHeight bank height, in length units
     * @param leftWidth width of the left plain, in length units
     * @param rightWidth width of the right plain, in length units
     * @param depth water depth, in length units
     * @param nMain Manning roughness of the main channel, above 0
     * @param nPlain Manning roughness of the plains, above 0
     * @param k unit factor of the Manning equation (1 for SI)
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float compoundConveyanceDcm(float bottomWidth, float sideSlope, float bankHeight, float leftWidth, float rightWidth, float depth, float nMain, float nPlain, float k) {
        return (float) Native.call(true, "compound_conveyance_dcm", new NativeStruct[] {}, new double[] {bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, nMain, nPlain, k}, -1);
    }

    /**
     * Single-channel conveyance of a compound section.
     *
     * @param bottomWidth bottom width of the main channel, in length units
     * @param sideSlope side slope of the main channel, no unit
     * @param bankHeight bank height, in length units
     * @param leftWidth width of the left plain, in length units
     * @param rightWidth width of the right plain, in length units
     * @param depth water depth, in length units
     * @param nMain Manning roughness of the main channel, above 0
     * @param nPlain Manning roughness of the plains, above 0
     * @param k unit factor of the Manning equation (1 for SI)
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double compoundConveyanceScm(double bottomWidth, double sideSlope, double bankHeight, double leftWidth, double rightWidth, double depth, double nMain, double nPlain, double k) {
        return Native.call(false, "compound_conveyance_scm", new NativeStruct[] {}, new double[] {bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, nMain, nPlain, k}, -1);
    }

    /**
     * Single-channel conveyance of a compound section. Binary32 form.
     *
     * @param bottomWidth bottom width of the main channel, in length units
     * @param sideSlope side slope of the main channel, no unit
     * @param bankHeight bank height, in length units
     * @param leftWidth width of the left plain, in length units
     * @param rightWidth width of the right plain, in length units
     * @param depth water depth, in length units
     * @param nMain Manning roughness of the main channel, above 0
     * @param nPlain Manning roughness of the plains, above 0
     * @param k unit factor of the Manning equation (1 for SI)
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float compoundConveyanceScm(float bottomWidth, float sideSlope, float bankHeight, float leftWidth, float rightWidth, float depth, float nMain, float nPlain, float k) {
        return (float) Native.call(true, "compound_conveyance_scm", new NativeStruct[] {}, new double[] {bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth, nMain, nPlain, k}, -1);
    }

    /**
     * Flow area of a compound section.
     *
     * @param bottomWidth bottom width of the main channel, in length units
     * @param sideSlope side slope of the main channel, no unit
     * @param bankHeight bank height, in length units
     * @param leftWidth width of the left plain, in length units
     * @param rightWidth width of the right plain, in length units
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double compoundFlowArea(double bottomWidth, double sideSlope, double bankHeight, double leftWidth, double rightWidth, double depth) {
        return Native.call(false, "compound_flow_area", new NativeStruct[] {}, new double[] {bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth}, -1);
    }

    /**
     * Flow area of a compound section. Binary32 form.
     *
     * @param bottomWidth bottom width of the main channel, in length units
     * @param sideSlope side slope of the main channel, no unit
     * @param bankHeight bank height, in length units
     * @param leftWidth width of the left plain, in length units
     * @param rightWidth width of the right plain, in length units
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float compoundFlowArea(float bottomWidth, float sideSlope, float bankHeight, float leftWidth, float rightWidth, float depth) {
        return (float) Native.call(true, "compound_flow_area", new NativeStruct[] {}, new double[] {bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth}, -1);
    }

    /**
     * Wetted perimeter of a compound section.
     *
     * @param bottomWidth bottom width of the main channel, in length units
     * @param sideSlope side slope of the main channel, no unit
     * @param bankHeight bank height, in length units
     * @param leftWidth width of the left plain, in length units
     * @param rightWidth width of the right plain, in length units
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double compoundWettedPerimeter(double bottomWidth, double sideSlope, double bankHeight, double leftWidth, double rightWidth, double depth) {
        return Native.call(false, "compound_wetted_perimeter", new NativeStruct[] {}, new double[] {bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth}, -1);
    }

    /**
     * Wetted perimeter of a compound section. Binary32 form.
     *
     * @param bottomWidth bottom width of the main channel, in length units
     * @param sideSlope side slope of the main channel, no unit
     * @param bankHeight bank height, in length units
     * @param leftWidth width of the left plain, in length units
     * @param rightWidth width of the right plain, in length units
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float compoundWettedPerimeter(float bottomWidth, float sideSlope, float bankHeight, float leftWidth, float rightWidth, float depth) {
        return (float) Native.call(true, "compound_wetted_perimeter", new NativeStruct[] {}, new double[] {bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth}, -1);
    }

    /**
     * Top width of a compound section.
     *
     * @param bottomWidth bottom width of the main channel, in length units
     * @param sideSlope side slope of the main channel, no unit
     * @param bankHeight bank height, in length units
     * @param leftWidth width of the left plain, in length units
     * @param rightWidth width of the right plain, in length units
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double compoundTopWidth(double bottomWidth, double sideSlope, double bankHeight, double leftWidth, double rightWidth, double depth) {
        return Native.call(false, "compound_top_width", new NativeStruct[] {}, new double[] {bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth}, -1);
    }

    /**
     * Top width of a compound section. Binary32 form.
     *
     * @param bottomWidth bottom width of the main channel, in length units
     * @param sideSlope side slope of the main channel, no unit
     * @param bankHeight bank height, in length units
     * @param leftWidth width of the left plain, in length units
     * @param rightWidth width of the right plain, in length units
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float compoundTopWidth(float bottomWidth, float sideSlope, float bankHeight, float leftWidth, float rightWidth, float depth) {
        return (float) Native.call(true, "compound_top_width", new NativeStruct[] {}, new double[] {bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth}, -1);
    }

    /**
     * Hydraulic radius of a compound section.
     *
     * @param bottomWidth bottom width of the main channel, in length units
     * @param sideSlope side slope of the main channel, no unit
     * @param bankHeight bank height, in length units
     * @param leftWidth width of the left plain, in length units
     * @param rightWidth width of the right plain, in length units
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double compoundHydraulicRadius(double bottomWidth, double sideSlope, double bankHeight, double leftWidth, double rightWidth, double depth) {
        return Native.call(false, "compound_hydraulic_radius", new NativeStruct[] {}, new double[] {bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth}, -1);
    }

    /**
     * Hydraulic radius of a compound section. Binary32 form.
     *
     * @param bottomWidth bottom width of the main channel, in length units
     * @param sideSlope side slope of the main channel, no unit
     * @param bankHeight bank height, in length units
     * @param leftWidth width of the left plain, in length units
     * @param rightWidth width of the right plain, in length units
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float compoundHydraulicRadius(float bottomWidth, float sideSlope, float bankHeight, float leftWidth, float rightWidth, float depth) {
        return (float) Native.call(true, "compound_hydraulic_radius", new NativeStruct[] {}, new double[] {bottomWidth, sideSlope, bankHeight, leftWidth, rightWidth, depth}, -1);
    }

    /**
     * Flow area of a parabolic section.
     *
     * @param c shape coefficient of the parabola, above 0
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double parabolaArea(double c, double depth) {
        return Native.call(false, "parabola_area", new NativeStruct[] {}, new double[] {c, depth}, -1);
    }

    /**
     * Flow area of a parabolic section. Binary32 form.
     *
     * @param c shape coefficient of the parabola, above 0
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float parabolaArea(float c, float depth) {
        return (float) Native.call(true, "parabola_area", new NativeStruct[] {}, new double[] {c, depth}, -1);
    }

    /**
     * Wetted perimeter of a parabolic section.
     *
     * @param c shape coefficient of the parabola, above 0
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double parabolaWettedPerimeter(double c, double depth) {
        return Native.call(false, "parabola_wetted_perimeter", new NativeStruct[] {}, new double[] {c, depth}, -1);
    }

    /**
     * Wetted perimeter of a parabolic section. Binary32 form.
     *
     * @param c shape coefficient of the parabola, above 0
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float parabolaWettedPerimeter(float c, float depth) {
        return (float) Native.call(true, "parabola_wetted_perimeter", new NativeStruct[] {}, new double[] {c, depth}, -1);
    }

    /**
     * Top width of a parabolic section.
     *
     * @param c shape coefficient of the parabola, above 0
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double parabolaTopWidth(double c, double depth) {
        return Native.call(false, "parabola_top_width", new NativeStruct[] {}, new double[] {c, depth}, -1);
    }

    /**
     * Top width of a parabolic section. Binary32 form.
     *
     * @param c shape coefficient of the parabola, above 0
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float parabolaTopWidth(float c, float depth) {
        return (float) Native.call(true, "parabola_top_width", new NativeStruct[] {}, new double[] {c, depth}, -1);
    }

    /**
     * Hydraulic radius of a parabolic section.
     *
     * @param c shape coefficient of the parabola, above 0
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static double parabolaHydraulicRadius(double c, double depth) {
        return Native.call(false, "parabola_hydraulic_radius", new NativeStruct[] {}, new double[] {c, depth}, -1);
    }

    /**
     * Hydraulic radius of a parabolic section. Binary32 form.
     *
     * @param c shape coefficient of the parabola, above 0
     * @param depth water depth, in length units
     * @return the result
     * @throws FluidChannelException when the library rejects an input
     */
    public static float parabolaHydraulicRadius(float c, float depth) {
        return (float) Native.call(true, "parabola_hydraulic_radius", new NativeStruct[] {}, new double[] {c, depth}, -1);
    }

    // BEGIN GENERATED PROPAGATE (tools/gen_java_propagate.py)

    /**
     * Rectangular weir discharge in cubed length units per time. Measured form: the result carries the propagated standard deviation.
     *
     * @param width width, in length units as a measured number
     * @param head head over the crest, in length units as a measured number
     * @param cd discharge coefficient, above 0 as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult rectangularWeirDischarge(Measured width, Measured head, Measured cd, Measured g) {
        return rectangularWeirDischargePropagate(new double[] {width.value(), head.value(), cd.value(), g.value()}, new double[] {width.stdDev(), head.stdDev(), cd.stdDev(), g.stdDev()}, null);
    }

    /**
     * Rectangular weir discharge in cubed length units per time. Array form of the propagation.
     *
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult rectangularWeirDischargePropagate(double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("rectangular_weir_discharge", null, values, new String[] {"width", "head", "cd", "g"}, stdDev, corr);
    }

    /**
     * V-notch weir discharge in cubed length units per time. Measured form: the result carries the propagated standard deviation.
     *
     * @param angle full notch angle, in radians as a measured number
     * @param head head over the crest, in length units as a measured number
     * @param cd discharge coefficient, above 0 as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult vNotchWeirDischarge(Measured angle, Measured head, Measured cd, Measured g) {
        return vNotchWeirDischargePropagate(new double[] {angle.value(), head.value(), cd.value(), g.value()}, new double[] {angle.stdDev(), head.stdDev(), cd.stdDev(), g.stdDev()}, null);
    }

    /**
     * V-notch weir discharge in cubed length units per time. Array form of the propagation.
     *
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult vNotchWeirDischargePropagate(double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("v_notch_weir_discharge", null, values, new String[] {"angle", "head", "cd", "g"}, stdDev, corr);
    }

    /**
     * Broad-crested weir discharge in cubed length units per time. Measured form: the result carries the propagated standard deviation.
     *
     * @param width width, in length units as a measured number
     * @param head head over the crest, in length units as a measured number
     * @param cd discharge coefficient, above 0 as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult broadCrestedWeirDischarge(Measured width, Measured head, Measured cd, Measured g) {
        return broadCrestedWeirDischargePropagate(new double[] {width.value(), head.value(), cd.value(), g.value()}, new double[] {width.stdDev(), head.stdDev(), cd.stdDev(), g.stdDev()}, null);
    }

    /**
     * Broad-crested weir discharge in cubed length units per time. Array form of the propagation.
     *
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult broadCrestedWeirDischargePropagate(double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("broad_crested_weir_discharge", null, values, new String[] {"width", "head", "cd", "g"}, stdDev, corr);
    }

    /**
     * Rectangular weir head in length units. Measured form: the result carries the propagated standard deviation.
     *
     * @param width width, in length units as a measured number
     * @param discharge discharge, in volume per unit of time as a measured number
     * @param cd discharge coefficient, above 0 as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult rectangularWeirHead(Measured width, Measured discharge, Measured cd, Measured g) {
        return rectangularWeirHeadPropagate(new double[] {width.value(), discharge.value(), cd.value(), g.value()}, new double[] {width.stdDev(), discharge.stdDev(), cd.stdDev(), g.stdDev()}, null);
    }

    /**
     * Rectangular weir head in length units. Array form of the propagation.
     *
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult rectangularWeirHeadPropagate(double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("rectangular_weir_head", null, values, new String[] {"width", "discharge", "cd", "g"}, stdDev, corr);
    }

    /**
     * Trapezoidal weir discharge. Measured form: the result carries the propagated standard deviation.
     *
     * @param width width, in length units as a measured number
     * @param sideSlope side slope, horizontal per vertical as a measured number
     * @param head head over the crest, in length units as a measured number
     * @param cd discharge coefficient, above 0 as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult trapezoidalWeirDischarge(Measured width, Measured sideSlope, Measured head, Measured cd, Measured g) {
        return trapezoidalWeirDischargePropagate(new double[] {width.value(), sideSlope.value(), head.value(), cd.value(), g.value()}, new double[] {width.stdDev(), sideSlope.stdDev(), head.stdDev(), cd.stdDev(), g.stdDev()}, null);
    }

    /**
     * Trapezoidal weir discharge. Array form of the propagation.
     *
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult trapezoidalWeirDischargePropagate(double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("trapezoidal_weir_discharge", null, values, new String[] {"width", "side_slope", "head", "cd", "g"}, stdDev, corr);
    }

    /**
     * Trapezoidal weir head. Measured form: the result carries the propagated standard deviation.
     *
     * @param width width, in length units as a measured number
     * @param sideSlope side slope, horizontal per vertical as a measured number
     * @param discharge discharge, in volume per unit of time as a measured number
     * @param cd discharge coefficient, above 0 as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult trapezoidalWeirHead(Measured width, Measured sideSlope, Measured discharge, Measured cd, Measured g) {
        return trapezoidalWeirHeadPropagate(new double[] {width.value(), sideSlope.value(), discharge.value(), cd.value(), g.value()}, new double[] {width.stdDev(), sideSlope.stdDev(), discharge.stdDev(), cd.stdDev(), g.stdDev()}, null);
    }

    /**
     * Trapezoidal weir head. Array form of the propagation.
     *
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult trapezoidalWeirHeadPropagate(double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("trapezoidal_weir_head", null, values, new String[] {"width", "side_slope", "discharge", "cd", "g"}, stdDev, corr);
    }

    /**
     * V-notch weir head. Measured form: the result carries the propagated standard deviation.
     *
     * @param angle full notch angle, in radians as a measured number
     * @param discharge discharge, in volume per unit of time as a measured number
     * @param cd discharge coefficient, above 0 as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult vNotchWeirHead(Measured angle, Measured discharge, Measured cd, Measured g) {
        return vNotchWeirHeadPropagate(new double[] {angle.value(), discharge.value(), cd.value(), g.value()}, new double[] {angle.stdDev(), discharge.stdDev(), cd.stdDev(), g.stdDev()}, null);
    }

    /**
     * V-notch weir head. Array form of the propagation.
     *
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult vNotchWeirHeadPropagate(double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("v_notch_weir_head", null, values, new String[] {"angle", "discharge", "cd", "g"}, stdDev, corr);
    }

    /**
     * Flow area in squared length units. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param depth water depth, in length units as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult flowArea(MeasuredSection section, Measured depth) {
        return flowAreaPropagate(section.section(), new double[] {depth.value()}, section.stdDevs(depth.stdDev()), null);
    }

    /**
     * Flow area in squared length units. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult flowAreaPropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("flow_area", section, values, new String[] {"depth"}, stdDev, corr);
    }

    /**
     * Wetted perimeter in length units. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param depth water depth, in length units as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult wettedPerimeter(MeasuredSection section, Measured depth) {
        return wettedPerimeterPropagate(section.section(), new double[] {depth.value()}, section.stdDevs(depth.stdDev()), null);
    }

    /**
     * Wetted perimeter in length units. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult wettedPerimeterPropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("wetted_perimeter", section, values, new String[] {"depth"}, stdDev, corr);
    }

    /**
     * Top width in length units. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param depth water depth, in length units as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult topWidth(MeasuredSection section, Measured depth) {
        return topWidthPropagate(section.section(), new double[] {depth.value()}, section.stdDevs(depth.stdDev()), null);
    }

    /**
     * Top width in length units. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult topWidthPropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("top_width", section, values, new String[] {"depth"}, stdDev, corr);
    }

    /**
     * Hydraulic radius in length units. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param depth water depth, in length units as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult hydraulicRadius(MeasuredSection section, Measured depth) {
        return hydraulicRadiusPropagate(section.section(), new double[] {depth.value()}, section.stdDevs(depth.stdDev()), null);
    }

    /**
     * Hydraulic radius in length units. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult hydraulicRadiusPropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("hydraulic_radius", section, values, new String[] {"depth"}, stdDev, corr);
    }

    /**
     * Centroid depth in length units. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param depth water depth, in length units as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult centroidDepth(MeasuredSection section, Measured depth) {
        return centroidDepthPropagate(section.section(), new double[] {depth.value()}, section.stdDevs(depth.stdDev()), null);
    }

    /**
     * Centroid depth in length units. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult centroidDepthPropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("centroid_depth", section, values, new String[] {"depth"}, stdDev, corr);
    }

    /**
     * Dimensionless Froude number. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param depth water depth, in length units as a measured number
     * @param discharge discharge, in volume per unit of time as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult froudeNumber(MeasuredSection section, Measured depth, Measured discharge, Measured g) {
        return froudeNumberPropagate(section.section(), new double[] {depth.value(), discharge.value(), g.value()}, section.stdDevs(depth.stdDev(), discharge.stdDev(), g.stdDev()), null);
    }

    /**
     * Dimensionless Froude number. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult froudeNumberPropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("froude_number", section, values, new String[] {"depth", "discharge", "g"}, stdDev, corr);
    }

    /**
     * Critical depth in length units. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param discharge discharge, in volume per unit of time as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult criticalDepth(MeasuredSection section, Measured discharge, Measured g) {
        return criticalDepthPropagate(section.section(), new double[] {discharge.value(), g.value()}, section.stdDevs(discharge.stdDev(), g.stdDev()), null);
    }

    /**
     * Critical depth in length units. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult criticalDepthPropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("critical_depth", section, values, new String[] {"discharge", "g"}, stdDev, corr);
    }

    /**
     * Specific energy in length units. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param depth water depth, in length units as a measured number
     * @param discharge discharge, in volume per unit of time as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult specificEnergy(MeasuredSection section, Measured depth, Measured discharge, Measured g) {
        return specificEnergyPropagate(section.section(), new double[] {depth.value(), discharge.value(), g.value()}, section.stdDevs(depth.stdDev(), discharge.stdDev(), g.stdDev()), null);
    }

    /**
     * Specific energy in length units. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult specificEnergyPropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("specific_energy", section, values, new String[] {"depth", "discharge", "g"}, stdDev, corr);
    }

    /**
     * Alternate depth in length units. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param depth water depth, in length units as a measured number
     * @param discharge discharge, in volume per unit of time as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult alternateDepth(MeasuredSection section, Measured depth, Measured discharge, Measured g) {
        return alternateDepthPropagate(section.section(), new double[] {depth.value(), discharge.value(), g.value()}, section.stdDevs(depth.stdDev(), discharge.stdDev(), g.stdDev()), null);
    }

    /**
     * Alternate depth in length units. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult alternateDepthPropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("alternate_depth", section, values, new String[] {"depth", "discharge", "g"}, stdDev, corr);
    }

    /**
     * Specific force in cubed length units. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param depth water depth, in length units as a measured number
     * @param discharge discharge, in volume per unit of time as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult specificForce(MeasuredSection section, Measured depth, Measured discharge, Measured g) {
        return specificForcePropagate(section.section(), new double[] {depth.value(), discharge.value(), g.value()}, section.stdDevs(depth.stdDev(), discharge.stdDev(), g.stdDev()), null);
    }

    /**
     * Specific force in cubed length units. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult specificForcePropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("specific_force", section, values, new String[] {"depth", "discharge", "g"}, stdDev, corr);
    }

    /**
     * Jump head loss in length units. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param depth water depth, in length units as a measured number
     * @param discharge discharge, in volume per unit of time as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult jumpHeadLoss(MeasuredSection section, Measured depth, Measured discharge, Measured g) {
        return jumpHeadLossPropagate(section.section(), new double[] {depth.value(), discharge.value(), g.value()}, section.stdDevs(depth.stdDev(), discharge.stdDev(), g.stdDev()), null);
    }

    /**
     * Jump head loss in length units. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult jumpHeadLossPropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("jump_head_loss", section, values, new String[] {"depth", "discharge", "g"}, stdDev, corr);
    }

    /**
     * Minimum specific energy in length units. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param discharge discharge, in volume per unit of time as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult minimumSpecificEnergy(MeasuredSection section, Measured discharge, Measured g) {
        return minimumSpecificEnergyPropagate(section.section(), new double[] {discharge.value(), g.value()}, section.stdDevs(discharge.stdDev(), g.stdDev()), null);
    }

    /**
     * Minimum specific energy in length units. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult minimumSpecificEnergyPropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("minimum_specific_energy", section, values, new String[] {"discharge", "g"}, stdDev, corr);
    }

    /**
     * Discharge at a given depth and energy. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param depth water depth, in length units as a measured number
     * @param energy specific energy, in length units as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult energyDischarge(MeasuredSection section, Measured depth, Measured energy, Measured g) {
        return energyDischargePropagate(section.section(), new double[] {depth.value(), energy.value(), g.value()}, section.stdDevs(depth.stdDev(), energy.stdDev(), g.stdDev()), null);
    }

    /**
     * Discharge at a given depth and energy. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult energyDischargePropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("energy_discharge", section, values, new String[] {"depth", "energy", "g"}, stdDev, corr);
    }

    /**
     * Maximum discharge at a given energy. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param energy specific energy, in length units as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult maxDischargeAtEnergy(MeasuredSection section, Measured energy, Measured g) {
        return maxDischargeAtEnergyPropagate(section.section(), new double[] {energy.value(), g.value()}, section.stdDevs(energy.stdDev(), g.stdDev()), null);
    }

    /**
     * Maximum discharge at a given energy. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult maxDischargeAtEnergyPropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("max_discharge_at_energy", section, values, new String[] {"energy", "g"}, stdDev, corr);
    }

    /**
     * Full-barrel discharge in volume per unit of time. Measured form: the result carries the propagated standard deviation.
     *
     * @param culvert the culvert with measured dimensions
     * @param loss head loss, in length units as a measured number
     * @param k unit factor of the Manning equation (1 for SI) as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult culvertFullFlowDischarge(MeasuredCulvert culvert, Measured loss, Measured k, Measured g) {
        return culvertFullFlowDischargePropagate(culvert.culvert(), new double[] {loss.value(), k.value(), g.value()}, culvert.stdDevs(loss.stdDev(), k.stdDev(), g.stdDev()), null);
    }

    /**
     * Full-barrel discharge in volume per unit of time. Array form of the propagation.
     *
     * @param culvert the culvert
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult culvertFullFlowDischargePropagate(Culvert culvert, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("culvert_full_flow_discharge", culvert, values, new String[] {"loss", "k", "g"}, stdDev, corr);
    }

    /**
     * Full-barrel culvert head loss in length units. Measured form: the result carries the propagated standard deviation.
     *
     * @param culvert the culvert with measured dimensions
     * @param discharge discharge, in volume per unit of time as a measured number
     * @param k unit factor of the Manning equation (1 for SI) as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult culvertFullFlowLoss(MeasuredCulvert culvert, Measured discharge, Measured k, Measured g) {
        return culvertFullFlowLossPropagate(culvert.culvert(), new double[] {discharge.value(), k.value(), g.value()}, culvert.stdDevs(discharge.stdDev(), k.stdDev(), g.stdDev()), null);
    }

    /**
     * Full-barrel culvert head loss in length units. Array form of the propagation.
     *
     * @param culvert the culvert
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult culvertFullFlowLossPropagate(Culvert culvert, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("culvert_full_flow_loss", culvert, values, new String[] {"discharge", "k", "g"}, stdDev, corr);
    }

    /**
     * Outlet-control discharge in volume per unit of time. Measured form: the result carries the propagated standard deviation.
     *
     * @param culvert the culvert with measured dimensions
     * @param headwater headwater depth above the inlet invert, in length units as a measured number
     * @param k unit factor of the Manning equation (1 for SI) as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @param outletDepth water depth at the outlet, in length units as a measured number
     * @param slope bed slope, no unit as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult culvertOutletControlDischarge(MeasuredCulvert culvert, Measured headwater, Measured k, Measured g, Measured outletDepth, Measured slope) {
        return culvertOutletControlDischargePropagate(culvert.culvert(), new double[] {headwater.value(), k.value(), g.value(), outletDepth.value(), slope.value()}, culvert.stdDevs(headwater.stdDev(), k.stdDev(), g.stdDev(), outletDepth.stdDev(), slope.stdDev()), null);
    }

    /**
     * Outlet-control discharge in volume per unit of time. Array form of the propagation.
     *
     * @param culvert the culvert
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult culvertOutletControlDischargePropagate(Culvert culvert, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("culvert_outlet_control_discharge", culvert, values, new String[] {"headwater", "k", "g", "outlet_depth", "slope"}, stdDev, corr);
    }

    /**
     * Outlet-control headwater in length units above the inlet invert. Measured form: the result carries the propagated standard deviation.
     *
     * @param culvert the culvert with measured dimensions
     * @param discharge discharge, in volume per unit of time as a measured number
     * @param k unit factor of the Manning equation (1 for SI) as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @param outletDepth water depth at the outlet, in length units as a measured number
     * @param slope bed slope, no unit as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult culvertOutletControlHeadwater(MeasuredCulvert culvert, Measured discharge, Measured k, Measured g, Measured outletDepth, Measured slope) {
        return culvertOutletControlHeadwaterPropagate(culvert.culvert(), new double[] {discharge.value(), k.value(), g.value(), outletDepth.value(), slope.value()}, culvert.stdDevs(discharge.stdDev(), k.stdDev(), g.stdDev(), outletDepth.stdDev(), slope.stdDev()), null);
    }

    /**
     * Outlet-control headwater in length units above the inlet invert. Array form of the propagation.
     *
     * @param culvert the culvert
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult culvertOutletControlHeadwaterPropagate(Culvert culvert, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("culvert_outlet_control_headwater", culvert, values, new String[] {"discharge", "k", "g", "outlet_depth", "slope"}, stdDev, corr);
    }

    /**
     * Dimensionless Manning friction slope. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param depth water depth, in length units as a measured number
     * @param discharge discharge, in volume per unit of time as a measured number
     * @param n Manning roughness, above 0 as a measured number
     * @param k unit factor of the Manning equation (1 for SI) as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult frictionSlope(MeasuredSection section, Measured depth, Measured discharge, Measured n, Measured k) {
        return frictionSlopePropagate(section.section(), new double[] {depth.value(), discharge.value(), n.value(), k.value()}, section.stdDevs(depth.stdDev(), discharge.stdDev(), n.stdDev(), k.stdDev()), null);
    }

    /**
     * Dimensionless Manning friction slope. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult frictionSlopePropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("friction_slope", section, values, new String[] {"depth", "discharge", "n", "k"}, stdDev, corr);
    }

    /**
     * Dimensionless depth gradient along the flow. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param depth water depth, in length units as a measured number
     * @param discharge discharge, in volume per unit of time as a measured number
     * @param n Manning roughness, above 0 as a measured number
     * @param slope bed slope, no unit as a measured number
     * @param k unit factor of the Manning equation (1 for SI) as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult gvfSlope(MeasuredSection section, Measured depth, Measured discharge, Measured n, Measured slope, Measured k, Measured g) {
        return gvfSlopePropagate(section.section(), new double[] {depth.value(), discharge.value(), n.value(), slope.value(), k.value(), g.value()}, section.stdDevs(depth.stdDev(), discharge.stdDev(), n.stdDev(), slope.stdDev(), k.stdDev(), g.stdDev()), null);
    }

    /**
     * Dimensionless depth gradient along the flow. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult gvfSlopePropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("gvf_slope", section, values, new String[] {"depth", "discharge", "n", "slope", "k", "g"}, stdDev, corr);
    }

    /**
     * Chezy normal depth in length units. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param discharge discharge, in volume per unit of time as a measured number
     * @param c Chezy coefficient as a measured number
     * @param slope bed slope, no unit as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult chezyNormalDepth(MeasuredSection section, Measured discharge, Measured c, Measured slope) {
        return chezyNormalDepthPropagate(section.section(), new double[] {discharge.value(), c.value(), slope.value()}, section.stdDevs(discharge.stdDev(), c.stdDev(), slope.stdDev()), null);
    }

    /**
     * Chezy normal depth in length units. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult chezyNormalDepthPropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("chezy_normal_depth", section, values, new String[] {"discharge", "c", "slope"}, stdDev, corr);
    }

    /**
     * Manning normal depth in length units. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param discharge discharge, in volume per unit of time as a measured number
     * @param n Manning roughness, above 0 as a measured number
     * @param slope bed slope, no unit as a measured number
     * @param k unit factor of the Manning equation (1 for SI) as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult normalDepth(MeasuredSection section, Measured discharge, Measured n, Measured slope, Measured k) {
        return normalDepthPropagate(section.section(), new double[] {discharge.value(), n.value(), slope.value(), k.value()}, section.stdDevs(discharge.stdDev(), n.stdDev(), slope.stdDev(), k.stdDev()), null);
    }

    /**
     * Manning normal depth in length units. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult normalDepthPropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("normal_depth", section, values, new String[] {"discharge", "n", "slope", "k"}, stdDev, corr);
    }

    /**
     * Engelund and Hansen bed-load rate, in volume per unit of time and width. Measured form: the result carries the propagated standard deviation.
     *
     * @param shearStress bed shear stress, in force per area as a measured number
     * @param criticalShields critical Shields parameter, no unit as a measured number
     * @param sedimentDensity sediment grain density, in mass per volume as a measured number
     * @param waterDensity water density, in mass per volume as a measured number
     * @param grainDiameter grain diameter, in length units as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @param viscosity kinematic viscosity, in length squared per time as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult bedloadEb(Measured shearStress, Measured criticalShields, Measured sedimentDensity, Measured waterDensity, Measured grainDiameter, Measured g, Measured viscosity) {
        return bedloadEbPropagate(new double[] {shearStress.value(), criticalShields.value(), sedimentDensity.value(), waterDensity.value(), grainDiameter.value(), g.value(), viscosity.value()}, new double[] {shearStress.stdDev(), criticalShields.stdDev(), sedimentDensity.stdDev(), waterDensity.stdDev(), grainDiameter.stdDev(), g.stdDev(), viscosity.stdDev()}, null);
    }

    /**
     * Engelund and Hansen bed-load rate, in volume per unit of time and width. Array form of the propagation.
     *
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult bedloadEbPropagate(double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("bedload_eb", null, values, new String[] {"shear_stress", "critical_shields", "sediment_density", "water_density", "grain_diameter", "g", "viscosity"}, stdDev, corr);
    }

    /**
     * Meyer-Peter and Mueller bed-load rate, in volume per unit of time and width. Measured form: the result carries the propagated standard deviation.
     *
     * @param shearStress bed shear stress, in force per area as a measured number
     * @param criticalShields critical Shields parameter, no unit as a measured number
     * @param sedimentDensity sediment grain density, in mass per volume as a measured number
     * @param waterDensity water density, in mass per volume as a measured number
     * @param grainDiameter grain diameter, in length units as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult bedloadMpm(Measured shearStress, Measured criticalShields, Measured sedimentDensity, Measured waterDensity, Measured grainDiameter, Measured g) {
        return bedloadMpmPropagate(new double[] {shearStress.value(), criticalShields.value(), sedimentDensity.value(), waterDensity.value(), grainDiameter.value(), g.value()}, new double[] {shearStress.stdDev(), criticalShields.stdDev(), sedimentDensity.stdDev(), waterDensity.stdDev(), grainDiameter.stdDev(), g.stdDev()}, null);
    }

    /**
     * Meyer-Peter and Mueller bed-load rate, in volume per unit of time and width. Array form of the propagation.
     *
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult bedloadMpmPropagate(double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("bedload_mpm", null, values, new String[] {"shear_stress", "critical_shields", "sediment_density", "water_density", "grain_diameter", "g"}, stdDev, corr);
    }

    /**
     * Critical bed shear stress in force per area. Measured form: the result carries the propagated standard deviation.
     *
     * @param criticalShields critical Shields parameter, no unit as a measured number
     * @param sedimentDensity sediment grain density, in mass per volume as a measured number
     * @param waterDensity water density, in mass per volume as a measured number
     * @param grainDiameter grain diameter, in length units as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult criticalShearStress(Measured criticalShields, Measured sedimentDensity, Measured waterDensity, Measured grainDiameter, Measured g) {
        return criticalShearStressPropagate(new double[] {criticalShields.value(), sedimentDensity.value(), waterDensity.value(), grainDiameter.value(), g.value()}, new double[] {criticalShields.stdDev(), sedimentDensity.stdDev(), waterDensity.stdDev(), grainDiameter.stdDev(), g.stdDev()}, null);
    }

    /**
     * Critical bed shear stress in force per area. Array form of the propagation.
     *
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult criticalShearStressPropagate(double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("critical_shear_stress", null, values, new String[] {"critical_shields", "sediment_density", "water_density", "grain_diameter", "g"}, stdDev, corr);
    }

    /**
     * Shields parameter, no unit. Measured form: the result carries the propagated standard deviation.
     *
     * @param shearStress bed shear stress, in force per area as a measured number
     * @param sedimentDensity sediment grain density, in mass per volume as a measured number
     * @param waterDensity water density, in mass per volume as a measured number
     * @param grainDiameter grain diameter, in length units as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult shieldsParameter(Measured shearStress, Measured sedimentDensity, Measured waterDensity, Measured grainDiameter, Measured g) {
        return shieldsParameterPropagate(new double[] {shearStress.value(), sedimentDensity.value(), waterDensity.value(), grainDiameter.value(), g.value()}, new double[] {shearStress.stdDev(), sedimentDensity.stdDev(), waterDensity.stdDev(), grainDiameter.stdDev(), g.stdDev()}, null);
    }

    /**
     * Shields parameter, no unit. Array form of the propagation.
     *
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult shieldsParameterPropagate(double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("shields_parameter", null, values, new String[] {"shear_stress", "sediment_density", "water_density", "grain_diameter", "g"}, stdDev, corr);
    }

    /**
     * Divided-channel conveyance of a compound section. Measured form: the result carries the propagated standard deviation.
     *
     * @param bottomWidth bottom width of the main channel, in length units as a measured number
     * @param sideSlope side slope of the main channel, no unit as a measured number
     * @param bankHeight bank height, in length units as a measured number
     * @param leftWidth width of the left plain, in length units as a measured number
     * @param rightWidth width of the right plain, in length units as a measured number
     * @param depth water depth, in length units as a measured number
     * @param nMain Manning roughness of the main channel, above 0 as a measured number
     * @param nPlain Manning roughness of the plains, above 0 as a measured number
     * @param k unit factor of the Manning equation (1 for SI) as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult compoundConveyanceDcm(Measured bottomWidth, Measured sideSlope, Measured bankHeight, Measured leftWidth, Measured rightWidth, Measured depth, Measured nMain, Measured nPlain, Measured k) {
        return compoundConveyanceDcmPropagate(new double[] {bottomWidth.value(), sideSlope.value(), bankHeight.value(), leftWidth.value(), rightWidth.value(), depth.value(), nMain.value(), nPlain.value(), k.value()}, new double[] {bottomWidth.stdDev(), sideSlope.stdDev(), bankHeight.stdDev(), leftWidth.stdDev(), rightWidth.stdDev(), depth.stdDev(), nMain.stdDev(), nPlain.stdDev(), k.stdDev()}, null);
    }

    /**
     * Divided-channel conveyance of a compound section. Array form of the propagation.
     *
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult compoundConveyanceDcmPropagate(double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("compound_conveyance_dcm", null, values, new String[] {"bottom_width", "side_slope", "bank_height", "left_width", "right_width", "depth", "n_main", "n_plain", "k"}, stdDev, corr);
    }

    /**
     * Single-channel conveyance of a compound section. Measured form: the result carries the propagated standard deviation.
     *
     * @param bottomWidth bottom width of the main channel, in length units as a measured number
     * @param sideSlope side slope of the main channel, no unit as a measured number
     * @param bankHeight bank height, in length units as a measured number
     * @param leftWidth width of the left plain, in length units as a measured number
     * @param rightWidth width of the right plain, in length units as a measured number
     * @param depth water depth, in length units as a measured number
     * @param nMain Manning roughness of the main channel, above 0 as a measured number
     * @param nPlain Manning roughness of the plains, above 0 as a measured number
     * @param k unit factor of the Manning equation (1 for SI) as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult compoundConveyanceScm(Measured bottomWidth, Measured sideSlope, Measured bankHeight, Measured leftWidth, Measured rightWidth, Measured depth, Measured nMain, Measured nPlain, Measured k) {
        return compoundConveyanceScmPropagate(new double[] {bottomWidth.value(), sideSlope.value(), bankHeight.value(), leftWidth.value(), rightWidth.value(), depth.value(), nMain.value(), nPlain.value(), k.value()}, new double[] {bottomWidth.stdDev(), sideSlope.stdDev(), bankHeight.stdDev(), leftWidth.stdDev(), rightWidth.stdDev(), depth.stdDev(), nMain.stdDev(), nPlain.stdDev(), k.stdDev()}, null);
    }

    /**
     * Single-channel conveyance of a compound section. Array form of the propagation.
     *
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult compoundConveyanceScmPropagate(double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("compound_conveyance_scm", null, values, new String[] {"bottom_width", "side_slope", "bank_height", "left_width", "right_width", "depth", "n_main", "n_plain", "k"}, stdDev, corr);
    }

    /**
     * Flow area of a compound section. Measured form: the result carries the propagated standard deviation.
     *
     * @param bottomWidth bottom width of the main channel, in length units as a measured number
     * @param sideSlope side slope of the main channel, no unit as a measured number
     * @param bankHeight bank height, in length units as a measured number
     * @param leftWidth width of the left plain, in length units as a measured number
     * @param rightWidth width of the right plain, in length units as a measured number
     * @param depth water depth, in length units as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult compoundFlowArea(Measured bottomWidth, Measured sideSlope, Measured bankHeight, Measured leftWidth, Measured rightWidth, Measured depth) {
        return compoundFlowAreaPropagate(new double[] {bottomWidth.value(), sideSlope.value(), bankHeight.value(), leftWidth.value(), rightWidth.value(), depth.value()}, new double[] {bottomWidth.stdDev(), sideSlope.stdDev(), bankHeight.stdDev(), leftWidth.stdDev(), rightWidth.stdDev(), depth.stdDev()}, null);
    }

    /**
     * Flow area of a compound section. Array form of the propagation.
     *
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult compoundFlowAreaPropagate(double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("compound_flow_area", null, values, new String[] {"bottom_width", "side_slope", "bank_height", "left_width", "right_width", "depth"}, stdDev, corr);
    }

    /**
     * Wetted perimeter of a compound section. Measured form: the result carries the propagated standard deviation.
     *
     * @param bottomWidth bottom width of the main channel, in length units as a measured number
     * @param sideSlope side slope of the main channel, no unit as a measured number
     * @param bankHeight bank height, in length units as a measured number
     * @param leftWidth width of the left plain, in length units as a measured number
     * @param rightWidth width of the right plain, in length units as a measured number
     * @param depth water depth, in length units as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult compoundWettedPerimeter(Measured bottomWidth, Measured sideSlope, Measured bankHeight, Measured leftWidth, Measured rightWidth, Measured depth) {
        return compoundWettedPerimeterPropagate(new double[] {bottomWidth.value(), sideSlope.value(), bankHeight.value(), leftWidth.value(), rightWidth.value(), depth.value()}, new double[] {bottomWidth.stdDev(), sideSlope.stdDev(), bankHeight.stdDev(), leftWidth.stdDev(), rightWidth.stdDev(), depth.stdDev()}, null);
    }

    /**
     * Wetted perimeter of a compound section. Array form of the propagation.
     *
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult compoundWettedPerimeterPropagate(double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("compound_wetted_perimeter", null, values, new String[] {"bottom_width", "side_slope", "bank_height", "left_width", "right_width", "depth"}, stdDev, corr);
    }

    /**
     * Top width of a compound section. Measured form: the result carries the propagated standard deviation.
     *
     * @param bottomWidth bottom width of the main channel, in length units as a measured number
     * @param sideSlope side slope of the main channel, no unit as a measured number
     * @param bankHeight bank height, in length units as a measured number
     * @param leftWidth width of the left plain, in length units as a measured number
     * @param rightWidth width of the right plain, in length units as a measured number
     * @param depth water depth, in length units as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult compoundTopWidth(Measured bottomWidth, Measured sideSlope, Measured bankHeight, Measured leftWidth, Measured rightWidth, Measured depth) {
        return compoundTopWidthPropagate(new double[] {bottomWidth.value(), sideSlope.value(), bankHeight.value(), leftWidth.value(), rightWidth.value(), depth.value()}, new double[] {bottomWidth.stdDev(), sideSlope.stdDev(), bankHeight.stdDev(), leftWidth.stdDev(), rightWidth.stdDev(), depth.stdDev()}, null);
    }

    /**
     * Top width of a compound section. Array form of the propagation.
     *
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult compoundTopWidthPropagate(double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("compound_top_width", null, values, new String[] {"bottom_width", "side_slope", "bank_height", "left_width", "right_width", "depth"}, stdDev, corr);
    }

    /**
     * Hydraulic radius of a compound section. Measured form: the result carries the propagated standard deviation.
     *
     * @param bottomWidth bottom width of the main channel, in length units as a measured number
     * @param sideSlope side slope of the main channel, no unit as a measured number
     * @param bankHeight bank height, in length units as a measured number
     * @param leftWidth width of the left plain, in length units as a measured number
     * @param rightWidth width of the right plain, in length units as a measured number
     * @param depth water depth, in length units as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult compoundHydraulicRadius(Measured bottomWidth, Measured sideSlope, Measured bankHeight, Measured leftWidth, Measured rightWidth, Measured depth) {
        return compoundHydraulicRadiusPropagate(new double[] {bottomWidth.value(), sideSlope.value(), bankHeight.value(), leftWidth.value(), rightWidth.value(), depth.value()}, new double[] {bottomWidth.stdDev(), sideSlope.stdDev(), bankHeight.stdDev(), leftWidth.stdDev(), rightWidth.stdDev(), depth.stdDev()}, null);
    }

    /**
     * Hydraulic radius of a compound section. Array form of the propagation.
     *
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult compoundHydraulicRadiusPropagate(double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("compound_hydraulic_radius", null, values, new String[] {"bottom_width", "side_slope", "bank_height", "left_width", "right_width", "depth"}, stdDev, corr);
    }

    /**
     * Flow area of a parabolic section. Measured form: the result carries the propagated standard deviation.
     *
     * @param c shape coefficient of the parabola, above 0 as a measured number
     * @param depth water depth, in length units as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult parabolaArea(Measured c, Measured depth) {
        return parabolaAreaPropagate(new double[] {c.value(), depth.value()}, new double[] {c.stdDev(), depth.stdDev()}, null);
    }

    /**
     * Flow area of a parabolic section. Array form of the propagation.
     *
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult parabolaAreaPropagate(double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("parabola_area", null, values, new String[] {"c", "depth"}, stdDev, corr);
    }

    /**
     * Wetted perimeter of a parabolic section. Measured form: the result carries the propagated standard deviation.
     *
     * @param c shape coefficient of the parabola, above 0 as a measured number
     * @param depth water depth, in length units as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult parabolaWettedPerimeter(Measured c, Measured depth) {
        return parabolaWettedPerimeterPropagate(new double[] {c.value(), depth.value()}, new double[] {c.stdDev(), depth.stdDev()}, null);
    }

    /**
     * Wetted perimeter of a parabolic section. Array form of the propagation.
     *
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult parabolaWettedPerimeterPropagate(double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("parabola_wetted_perimeter", null, values, new String[] {"c", "depth"}, stdDev, corr);
    }

    /**
     * Top width of a parabolic section. Measured form: the result carries the propagated standard deviation.
     *
     * @param c shape coefficient of the parabola, above 0 as a measured number
     * @param depth water depth, in length units as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult parabolaTopWidth(Measured c, Measured depth) {
        return parabolaTopWidthPropagate(new double[] {c.value(), depth.value()}, new double[] {c.stdDev(), depth.stdDev()}, null);
    }

    /**
     * Top width of a parabolic section. Array form of the propagation.
     *
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult parabolaTopWidthPropagate(double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("parabola_top_width", null, values, new String[] {"c", "depth"}, stdDev, corr);
    }

    /**
     * Hydraulic radius of a parabolic section. Measured form: the result carries the propagated standard deviation.
     *
     * @param c shape coefficient of the parabola, above 0 as a measured number
     * @param depth water depth, in length units as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult parabolaHydraulicRadius(Measured c, Measured depth) {
        return parabolaHydraulicRadiusPropagate(new double[] {c.value(), depth.value()}, new double[] {c.stdDev(), depth.stdDev()}, null);
    }

    /**
     * Hydraulic radius of a parabolic section. Array form of the propagation.
     *
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult parabolaHydraulicRadiusPropagate(double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("parabola_hydraulic_radius", null, values, new String[] {"c", "depth"}, stdDev, corr);
    }

    /**
     * Standard-step depth in length units. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param reach the reach data with measured fields
     * @param depth water depth, in length units as a measured number
     * @param dx distance to the next station, in length units as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult standardStepDepth(MeasuredSection section, MeasuredReach reach, Measured depth, Measured dx) {
        return standardStepDepthPropagate(section.section(), reach.reach(), new double[] {depth.value(), dx.value()}, reach.stdDevs(section.stdDevs(), depth.stdDev(), dx.stdDev()), null);
    }

    /**
     * Standard-step depth in length units. Array form of the propagation.
     *
     * @param section the channel shape
     * @param reach the reach data
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult standardStepDepthPropagate(Section section, Reach reach, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("standard_step_depth", section, reach, values, new String[] {"depth", "dx"}, stdDev, corr);
    }

    /**
     * Chezy coefficient. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param depth water depth, in length units as a measured number
     * @param discharge discharge, in volume per unit of time as a measured number
     * @param slope bed slope, no unit as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult chezyCoefficient(MeasuredSection section, Measured depth, Measured discharge, Measured slope) {
        return chezyCoefficientPropagate(section.section(), new double[] {depth.value(), discharge.value(), slope.value()}, section.stdDevs(depth.stdDev(), discharge.stdDev(), slope.stdDev()), null);
    }

    /**
     * Chezy coefficient. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult chezyCoefficientPropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("chezy_coefficient", section, values, new String[] {"depth", "discharge", "slope"}, stdDev, corr);
    }

    /**
     * Chezy discharge in volume per unit of time. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param depth water depth, in length units as a measured number
     * @param c Chezy coefficient as a measured number
     * @param slope bed slope, no unit as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult chezyDischarge(MeasuredSection section, Measured depth, Measured c, Measured slope) {
        return chezyDischargePropagate(section.section(), new double[] {depth.value(), c.value(), slope.value()}, section.stdDevs(depth.stdDev(), c.stdDev(), slope.stdDev()), null);
    }

    /**
     * Chezy discharge in volume per unit of time. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult chezyDischargePropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("chezy_discharge", section, values, new String[] {"depth", "c", "slope"}, stdDev, corr);
    }

    /**
     * Dimensionless critical bed slope. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param discharge discharge, in volume per unit of time as a measured number
     * @param n Manning roughness, above 0 as a measured number
     * @param k unit factor of the Manning equation (1 for SI) as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult criticalSlope(MeasuredSection section, Measured discharge, Measured n, Measured k, Measured g) {
        return criticalSlopePropagate(section.section(), new double[] {discharge.value(), n.value(), k.value(), g.value()}, section.stdDevs(discharge.stdDev(), n.stdDev(), k.stdDev(), g.stdDev()), null);
    }

    /**
     * Dimensionless critical bed slope. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult criticalSlopePropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("critical_slope", section, values, new String[] {"discharge", "n", "k", "g"}, stdDev, corr);
    }

    /**
     * Manning discharge in volume per unit of time. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param depth water depth, in length units as a measured number
     * @param n Manning roughness, above 0 as a measured number
     * @param slope bed slope, no unit as a measured number
     * @param k unit factor of the Manning equation (1 for SI) as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult manningDischarge(MeasuredSection section, Measured depth, Measured n, Measured slope, Measured k) {
        return manningDischargePropagate(section.section(), new double[] {depth.value(), n.value(), slope.value(), k.value()}, section.stdDevs(depth.stdDev(), n.stdDev(), slope.stdDev(), k.stdDev()), null);
    }

    /**
     * Manning discharge in volume per unit of time. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult manningDischargePropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("manning_discharge", section, values, new String[] {"depth", "n", "slope", "k"}, stdDev, corr);
    }

    /**
     * Manning roughness. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param depth water depth, in length units as a measured number
     * @param discharge discharge, in volume per unit of time as a measured number
     * @param slope bed slope, no unit as a measured number
     * @param k unit factor of the Manning equation (1 for SI) as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult manningRoughness(MeasuredSection section, Measured depth, Measured discharge, Measured slope, Measured k) {
        return manningRoughnessPropagate(section.section(), new double[] {depth.value(), discharge.value(), slope.value(), k.value()}, section.stdDevs(depth.stdDev(), discharge.stdDev(), slope.stdDev(), k.stdDev()), null);
    }

    /**
     * Manning roughness. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult manningRoughnessPropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("manning_roughness", section, values, new String[] {"depth", "discharge", "slope", "k"}, stdDev, corr);
    }

    /**
     * Mean boundary shear stress. Measured form: the result carries the propagated standard deviation.
     *
     * @param section the channel shape with measured dimensions
     * @param depth water depth, in length units as a measured number
     * @param slope bed slope, no unit as a measured number
     * @param density fluid density, in mass per volume as a measured number
     * @param g gravity, in length per time squared as a measured number
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult meanBoundaryShearStress(MeasuredSection section, Measured depth, Measured slope, Measured density, Measured g) {
        return meanBoundaryShearStressPropagate(section.section(), new double[] {depth.value(), slope.value(), density.value(), g.value()}, section.stdDevs(depth.stdDev(), slope.stdDev(), density.stdDev(), g.stdDev()), null);
    }

    /**
     * Mean boundary shear stress. Array form of the propagation.
     *
     * @param section the channel shape
     * @param values the scalar inputs in plain-call order
     * @param stdDev the standard deviations: the section dimensions first, then the scalar inputs
     * @param corr the correlation matrix, or null for independent inputs
     * @return the value, standard deviation, gradient and warnings
     * @throws FluidChannelException when the library rejects an input or the output is unavailable
     */
    public static UncertainResult meanBoundaryShearStressPropagate(Section section, double[] values, double[] stdDev, double[][] corr) {
        return Native.propagate("mean_boundary_shear_stress", section, values, new String[] {"depth", "slope", "density", "g"}, stdDev, corr);
    }

    // END GENERATED PROPAGATE
}
