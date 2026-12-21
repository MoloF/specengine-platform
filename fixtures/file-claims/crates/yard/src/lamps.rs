//! Lamps on the buoys (LAW-LAMP).
//! @implements LAW-LAMP@1

/// A lamp on one buoy.
pub struct Lamp;

// @implements LAW-BEAM@1
pub fn beam_system() -> u32 {
    2
}

pub fn sweep_system() -> u32 {
    // @implements LAW-BEAM
    3
}

// @implements LAW-WRECK@1
pub fn wreck_system() -> u32 {
    let x = 1 2;
    x
}
