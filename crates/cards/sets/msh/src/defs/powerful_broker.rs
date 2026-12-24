use crate::ids::POWERFUL_BROKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Powerful Broker: {T}: For each kind of counter on target permanent or player, give that permanent or player another counter of that kind. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POWERFUL_BROKER,
        "Powerful Broker",
        "{2}{G}",
        &["Human", "Villain"],
        3,
        3,
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::Tap],
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Object(ObjectFilter::permanent()),
                TargetFilter::Player(ControllerFilter::Any),
            ]))],
            Effect::AnotherCounterOfEachKind {
                target: 0,
                or_remove: false,
            },
        )
        .with_text("{T}: For each kind of counter on target permanent or player, give that permanent or player another counter of that kind. Activate only as a sorcery."),
    )
}
