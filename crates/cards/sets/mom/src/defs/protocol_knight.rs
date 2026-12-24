use crate::helpers::*;
use crate::ids::PROTOCOL_KNIGHT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Protocol Knight: When this creature enters, tap target creature an opponent controls. Put a stun counter on that creature if you control another Knight. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROTOCOL_KNIGHT,
        "Protocol Knight",
        "{3}{U}",
        &["Human", "Knight"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                // Ruling: checked as it resolves.
                Effect::when(
                    you_control_one(ObjectFilter::permanent().subtype("Knight").you_control().other()),
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: stun(),
                        count: mtg_engine_core::effect::Amount::Fixed(1),
                    },
                ),
            ]),
        )
        .with_text("When this creature enters, tap target creature an opponent controls. Put a stun counter on that creature if you control another Knight."),
    )
}
