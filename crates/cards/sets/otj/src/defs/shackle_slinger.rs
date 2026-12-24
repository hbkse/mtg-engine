use crate::helpers::*;
use crate::ids::SHACKLE_SLINGER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shackle Slinger: Whenever you cast your second spell each turn, choose target creature an opponent controls. If it's tapped, put a stun counter on it. Otherwise, tap it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHACKLE_SLINGER,
        "Shackle Slinger",
        "{2}{U}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![TargetSpec::object(opponents_creature())],
            Effect::if_else(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().tapped(true),
                },
                put_counters(Objects::Target(0), named("stun"), 1),
                Effect::Tap(Objects::Target(0)),
            ),
        )
        .with_text("Whenever you cast your second spell each turn, choose target creature an opponent controls. If it's tapped, put a stun counter on it. Otherwise, tap it."),
    )
}
