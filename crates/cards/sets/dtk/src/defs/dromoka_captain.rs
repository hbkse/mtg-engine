use crate::ids::DROMOKA_CAPTAIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Dromoka Captain: First strike
// Whenever this creature attacks, bolster 1. (Choose a creature with the least toughness among creatures you control and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROMOKA_CAPTAIN,
        "Dromoka Captain",
        "{2}{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::bolster(Amount::Fixed(1)),
        )
        .with_text("Whenever this creature attacks, bolster 1."),
    )
}
