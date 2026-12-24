use crate::helpers::*;
use crate::ids::WEREBEAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Werebear: {T}: Add {G}.
// Threshold — This creature gets +3/+3 as long as there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEREBEAR,
        "Werebear",
        "{1}{G}",
        &["Human", "Bear", "Druid"],
        1,
        1,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
    .with_ability(threshold_pump(3, 3))
}
