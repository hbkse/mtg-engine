use crate::helpers::*;
use crate::ids::HEARTWOOD_DRYAD;
use mtg_engine_core::card::CardDefinition;

// Heartwood Dryad: This creature can block creatures with shadow as though it had shadow.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEARTWOOD_DRYAD,
        "Heartwood Dryad",
        "{1}{G}",
        &["Dryad"],
        2,
        1,
    )
    .with_ability(blocks_as_though_it_had_shadow())
}
