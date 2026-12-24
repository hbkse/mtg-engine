use crate::ids::ABZAN_SKYCAPTAIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Abzan Skycaptain: Flying
// When this creature dies, bolster 2. (Choose a creature with the least toughness among creatures you control and put two +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABZAN_SKYCAPTAIN,
        "Abzan Skycaptain",
        "{3}{W}",
        &["Bird", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::bolster(Amount::Fixed(2)),
        )
        .with_text("When this creature dies, bolster 2."),
    )
}
