//! Mutation tests for the parameter-field table of the C library error codes.
use ricemath_fluid_channel::Error;
use ricemath_fluid_channel_capi::{
    RM_FLUIDCHANNEL_INVALID_INPUT, RM_FLUIDCHANNEL_OUT_OF_RANGE, error_code,
};

const PARAMS: [&str; 4] = ["stations", "stations_len", "depths_len", "out"];

#[test]
fn core_field_depths_maps_to_depths_len_position() {
    let e = Error::InvalidInput {
        name: "depths",
        reason: "r",
    };
    // `depths_len` is the third parameter, so the position is 3.
    assert_eq!(
        error_code(&e, &PARAMS),
        RM_FLUIDCHANNEL_INVALID_INPUT + 256 * 3
    );
    let e = Error::OutOfRange {
        name: "depths",
        reason: "r",
    };
    assert_eq!(
        error_code(&e, &PARAMS),
        RM_FLUIDCHANNEL_OUT_OF_RANGE + 256 * 3
    );
}

#[test]
fn depths_without_depths_len_parameter_has_no_position() {
    let e = Error::InvalidInput {
        name: "depths",
        reason: "r",
    };
    assert_eq!(
        error_code(&e, &["stations", "out"]),
        RM_FLUIDCHANNEL_INVALID_INPUT
    );
}

#[test]
fn depths_len_name_still_matches_directly() {
    let e = Error::InvalidInput {
        name: "depths_len",
        reason: "r",
    };
    assert_eq!(
        error_code(&e, &PARAMS),
        RM_FLUIDCHANNEL_INVALID_INPUT + 256 * 3
    );
}
