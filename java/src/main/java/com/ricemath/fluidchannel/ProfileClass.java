package com.ricemath.fluidchannel;

/** The class of a water surface profile. */
public enum ProfileClass {
    /** Profile M1. */
    M1,
    /** Profile M2. */
    M2,
    /** Profile M3. */
    M3,
    /** Profile S1. */
    S1,
    /** Profile S2. */
    S2,
    /** Profile S3. */
    S3,
    /** Profile C1. */
    C1,
    /** Profile C3. */
    C3,
    /** Profile H2. */
    H2,
    /** Profile H3. */
    H3,
    /** Profile A2. */
    A2,
    /** Profile A3. */
    A3;

    /**
     * Maps the code of the C library (1 to 12) to a class.
     *
     * @param code the code
     * @return the class
     */
    static ProfileClass of(int code) {
        return values()[code - 1];
    }
}
