use crate::ids::DROWNYARD_EXPLORERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Drownyard Explorers: When this creature enters, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROWNYARD_EXPLORERS,
        "Drownyard Explorers",
        "{3}{U}",
        &["Human", "Wizard"],
        2,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::investigate())
            .with_text("When this creature enters, investigate."),
    )
}
