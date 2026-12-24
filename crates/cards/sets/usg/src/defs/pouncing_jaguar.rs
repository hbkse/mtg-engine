use crate::ids::POUNCING_JAGUAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Pouncing Jaguar: Echo {G} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(POUNCING_JAGUAR, "Pouncing Jaguar", "{G}", &["Cat"], 2, 2)
        .with_ability(Ability::echo("{G}"))
}
