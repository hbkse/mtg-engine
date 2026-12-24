use crate::ids::LOST_LEGION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Lost Legion: When this creature enters, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOST_LEGION,
        "Lost Legion",
        "{1}{B}{B}",
        &["Spirit", "Knight"],
        2,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::scry(2)).with_text("When this creature enters, scry 2."),
    )
}
