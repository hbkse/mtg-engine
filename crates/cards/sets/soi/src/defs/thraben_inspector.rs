use crate::ids::THRABEN_INSPECTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Thraben Inspector: When this creature enters, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRABEN_INSPECTOR,
        "Thraben Inspector",
        "{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::investigate())
            .with_text("When this creature enters, investigate."),
    )
}
