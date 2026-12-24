use crate::ids::HOLLOWHENGE_SCAVENGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Hollowhenge Scavenger: Morbid — When this creature enters, if a creature died this turn, you gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOLLOWHENGE_SCAVENGER,
        "Hollowhenge Scavenger",
        "{3}{G}{G}",
        &["Elemental"],
        4,
        5,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::creature_died_this_turn(),
            vec![],
            Effect::gain_life(5),
        )
        .with_text(
            "Morbid — When this creature enters, if a creature died this turn, you gain 5 life.",
        ),
    )
}
