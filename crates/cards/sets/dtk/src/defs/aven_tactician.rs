use crate::ids::AVEN_TACTICIAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Aven Tactician: Flying
// When this creature enters, bolster 1. (Choose a creature with the least toughness among creatures you control and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_TACTICIAN,
        "Aven Tactician",
        "{4}{W}",
        &["Bird", "Soldier"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::bolster(Amount::Fixed(1)),
        )
        .with_text("When this creature enters, bolster 1."),
    )
}
