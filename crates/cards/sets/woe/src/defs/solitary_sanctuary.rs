use crate::helpers::*;
use crate::ids::SOLITARY_SANCTUARY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Solitary Sanctuary: When this enchantment enters, tap target creature an opponent controls and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// Whenever you tap an untapped creature an opponent controls, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SOLITARY_SANCTUARY, "Solitary Sanctuary", "{2}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
                tap_and_stun(Objects::Target(0)),
            )
            .with_text("When this enchantment enters, tap target creature an opponent controls and put a stun counter on it."),
        )
        .with_ability(
            // Rule 701.26a: "you tap" is the player who tapped it.
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::Tapped)
                        .object(ObjectFilter::creature().opponent_controls())
                        .with(EventPredicate::CauseControlledBy(Who::You)),
                ),
                vec![TargetSpec::object(ObjectFilter::creature().you_control())],
                plus_one(Objects::Target(0), 1),
            )
            .with_text("Whenever you tap an untapped creature an opponent controls, put a +1/+1 counter on target creature you control."),
        )
}
