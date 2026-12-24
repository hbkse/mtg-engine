use crate::helpers::*;
use crate::ids::SERPENT_WARRIOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Serpent Warrior: When this creature enters, you lose 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERPENT_WARRIOR,
        "Serpent Warrior",
        "{2}{B}",
        &["Snake", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(lose(3, PlayerRef::Controller))
            .with_text("When this creature enters, you lose 3 life."),
    )
}
