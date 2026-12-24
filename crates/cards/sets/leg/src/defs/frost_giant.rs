use crate::ids::FROST_GIANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Frost Giant: Rampage 2
pub fn card() -> CardDefinition {
    CardDefinition::creature(FROST_GIANT, "Frost Giant", "{3}{R}{R}{R}", &["Giant"], 4, 4)
        .with_ability(Ability::rampage(2))
}
