use crate::ids::AXEBANE_STAG;
use mtg_engine_core::card::*;

// Axebane Stag:
pub fn card() -> CardDefinition {
    CardDefinition::creature(AXEBANE_STAG, "Axebane Stag", "{6}{G}", &["Elk"], 6, 7)
}
