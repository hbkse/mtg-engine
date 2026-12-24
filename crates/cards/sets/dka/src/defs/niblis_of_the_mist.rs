use crate::ids::NIBLIS_OF_THE_MIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Niblis of the Mist: Flying
// When this creature enters, you may tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIBLIS_OF_THE_MIST,
        "Niblis of the Mist",
        "{2}{W}",
        &["Spirit"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature())],
            Effect::Optional {
                effect: Box::new(Effect::Tap(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may tap target creature."),
    )
}
