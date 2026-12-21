//! The buoy yard: lamps and tides run as systems each tick (LAW-YARD).
//! @implements LAW-YARD@1

pub mod lamps;
pub mod tides;

/// The yard's systems, run once per tick.
pub fn add_systems() -> u32 {
    lamps::beam_system() + tides::tide_system()
}
