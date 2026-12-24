use crate::helpers::*;
use crate::ids::ACCURSED_CENTAUR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Accursed Centaur: When this creature enters, sacrifice a creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACCURSED_CENTAUR,
        "Accursed Centaur",
        "{B}",
        &["Zombie", "Centaur"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(sacrifices(
            PlayerRef::Controller,
            ObjectFilter::creature(),
            1,
        ))
        .with_text("When this creature enters, sacrifice a creature."),
    )
}
