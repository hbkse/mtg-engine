use crate::helpers::*;
use crate::ids::TOXIC_ABOMINATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Toxic Abomination: When this creature enters, you lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOXIC_ABOMINATION,
        "Toxic Abomination",
        "{1}{B}",
        &["Phyrexian", "Zombie"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(lose(2, PlayerRef::Controller))
            .with_text("When this creature enters, you lose 2 life."),
    )
}
