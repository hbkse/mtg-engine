use crate::ids::MAULFIST_REVOLUTIONARY;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetFilter, TargetSpec};

// Maulfist Revolutionary: Trample
// When this creature enters or dies, for each kind of counter on target permanent or player, give that permanent or player another counter of that kind.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAULFIST_REVOLUTIONARY,
        "Maulfist Revolutionary",
        "{1}{G}{G}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Object(ObjectFilter::permanent()),
                TargetFilter::Player(mtg_engine_core::target::ControllerFilter::Any),
            ]))],
            Effect::AnotherCounterOfEachKind {
                target: 0,
                or_remove: false,
            },
        )
        .with_text("When this creature enters or dies, for each kind of counter on target permanent or player, give that permanent or player another counter of that kind."),
    )
}
