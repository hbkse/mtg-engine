use crate::ids::AXEBANE_BEAST;
use mtg_engine_core::card::CardDefinition;

// Axebane Beast: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(AXEBANE_BEAST, "Axebane Beast", "{3}{G}", &["Beast"], 3, 4)
}
