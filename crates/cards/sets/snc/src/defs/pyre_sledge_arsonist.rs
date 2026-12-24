use crate::helpers::*;
use crate::ids::PYRE_SLEDGE_ARSONIST;
use mtg_engine_core::ability::{Ability, Cost, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::TargetSpec;

// Pyre-Sledge Arsonist: {1}, {T}: This creature deals X damage to any target, where X is the number of permanents you've sacrificed this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PYRE_SLEDGE_ARSONIST,
        "Pyre-Sledge Arsonist",
        "{2}{R}",
        &["Lizard", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::CountEvents {
                    event: EventFilter::new(EventKind::Sacrificed).by(Who::You),
                    window: Window::ThisTurn,
                },
            },
        )
        .with_text("{1}, {T}: This creature deals X damage to any target, where X is the number of permanents you've sacrificed this turn."),
    )
}
