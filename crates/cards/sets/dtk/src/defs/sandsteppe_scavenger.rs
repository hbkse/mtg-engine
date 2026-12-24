use crate::ids::SANDSTEPPE_SCAVENGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sandsteppe Scavenger: When this creature enters, bolster 2. (Choose a creature with the least toughness among creatures you control and put two +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANDSTEPPE_SCAVENGER,
        "Sandsteppe Scavenger",
        "{4}{G}",
        &["Dog", "Scout"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::bolster(Amount::Fixed(2)),
        )
        .with_text("When this creature enters, bolster 2."),
    )
}
