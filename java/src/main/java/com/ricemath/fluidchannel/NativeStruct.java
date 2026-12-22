package com.ricemath.fluidchannel;

import java.lang.foreign.MemorySegment;

/** A value that the binding copies into the memory of a C struct for one call. */
interface NativeStruct {
    /**
     * Returns the size in bytes of the C struct.
     *
     * @param f32 true for the binary32 struct
     * @return the size in bytes
     */
    long size(boolean f32);

    /**
     * Writes the fields into the C struct.
     *
     * @param segment memory of at least {@code size(f32)} bytes
     * @param f32 true for the binary32 struct
     */
    void write(MemorySegment segment, boolean f32);
}
