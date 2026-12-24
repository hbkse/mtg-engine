use crate::ids::SANDCRAFTER_MAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sandcrafter Mage: When this creature enters, bolster 1. (Choose a creature with the least toughness among creatures you control and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANDCRAFTER_MAGE,
        "Sandcrafter Mage",
        "{2}{W}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::bolster(Amount::Fixed(1)),
        )
        .with_text("When this creature enters, bolster 1."),
    )
}
