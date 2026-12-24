use crate::ids::NIBLIS_OF_THE_URN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Niblis of the Urn: Flying
// Whenever this creature attacks, you may tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIBLIS_OF_THE_URN,
        "Niblis of the Urn",
        "{1}{W}",
        &["Spirit"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::creature())],
            Effect::Optional {
                effect: Box::new(Effect::Tap(Objects::Target(0))),
            },
        )
        .with_text("Whenever this creature attacks, you may tap target creature."),
    )
}
