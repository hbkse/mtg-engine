use crate::ids::CHIEF_MILES_OBRIEN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chief Miles O'Brien: Seek out — Whenever you draw your second card each turn, double the number of each kind of counter on target artifact or creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHIEF_MILES_OBRIEN,
        "Chief Miles O'Brien",
        "{2}{U}",
        &["Human", "Artificer"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .any_type(&[CardType::Artifact, CardType::Creature])
                    .you_control(),
            )],
            Effect::DoubleCounters {
                on: Objects::Target(0),
                counter: None,
            },
        )
        .with_text("Seek out — Whenever you draw your second card each turn, double the number of each kind of counter on target artifact or creature you control."),
    )
}
