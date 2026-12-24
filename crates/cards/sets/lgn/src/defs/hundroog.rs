use crate::ids::HUNDROOG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Hundroog: Cycling {3} ({3}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HUNDROOG, "Hundroog", "{6}{G}", &["Beast"], 4, 7)
        .with_ability(Ability::cycling("{3}"))
}
