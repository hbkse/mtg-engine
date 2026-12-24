use crate::helpers::*;
use crate::ids::TEST_OF_PRIORITIES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Test of Priorities: Choose one —
// • Power to Engines — Surveil 2, then draw a card.
// • Power to Life Support — Exile target creature you control. Return that card to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TEST_OF_PRIORITIES, "Test of Priorities", "{1}{U}").modal(vec![
        (
            vec![],
            Effect::seq(vec![Effect::surveil(2), Effect::draw(1)]),
        ),
        (
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("exiled"),
                        n: 1,
                    },
                    // "That card" as it became in exile (603.7c).
                    at_next_end_step(Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: true,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    }),
                ),
            ]),
        ),
    ])
}
