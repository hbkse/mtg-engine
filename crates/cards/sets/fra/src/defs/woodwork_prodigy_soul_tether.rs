use crate::helpers::*;
use crate::ids::WOODWORK_PRODIGY_SOUL_TETHER;
use mtg_engine_core::card::CardDefinition;

// Woodwork Prodigy: At the beginning of your upkeep, if this creature isn't prepared, it becomes prepared.
// // Soul Tether: Create a Heartwood token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOODWORK_PRODIGY_SOUL_TETHER,
        "Woodwork Prodigy",
        "{2}{R/G}",
        &["Cat", "Druid"],
        3,
        3,
    )
    .with_ability(upkeep_prepare(
        "At the beginning of your upkeep, if this creature isn't prepared, it becomes prepared.",
    ))
    .with_prepare_spell(soul_tether(WOODWORK_PRODIGY_SOUL_TETHER))
}
