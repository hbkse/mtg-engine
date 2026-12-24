use crate::ids::ACRIDIAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Acridian: Echo {1}{G} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ACRIDIAN, "Acridian", "{1}{G}", &["Insect"], 2, 4)
        .with_ability(Ability::echo("{1}{G}"))
}
