use crate::helpers::*;
use crate::ids::GUTWRENCHER_ONI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Gutwrencher Oni: Trample
// At the beginning of your upkeep, discard a card if you don't control an Ogre.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUTWRENCHER_ONI,
        "Gutwrencher Oni",
        "{3}{B}{B}",
        &["Demon", "Spirit"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::when(you_control_no("Ogre"), discard(1)),
        )
        .with_text("At the beginning of your upkeep, discard a card if you don't control an Ogre."),
    )
}
