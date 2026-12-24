use crate::ids::RAIN_SLICKED_COPSE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Rain-Slicked Copse: ({T}: Add {G} or {U}.)
// This land enters tapped.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(RAIN_SLICKED_COPSE, "Rain-Slicked Copse")
        .with_subtypes(&["Forest", "Island"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::cycling("{2}"))
}
