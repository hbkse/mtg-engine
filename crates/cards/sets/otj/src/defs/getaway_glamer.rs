use crate::helpers::*;
use crate::ids::GETAWAY_GLAMER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Getaway Glamer: Spree (Choose one or more additional costs.)
// + {1} — Exile target nontoken creature. Return it to the battlefield under its owner's control at the beginning of the next end step.
// + {2} — Destroy target creature if no other creature has greater power.
pub fn card() -> CardDefinition {
    let others = || ObjectFilter::creature().other_than_target(0);
    CardDefinition::instant(GETAWAY_GLAMER, "Getaway Glamer", "{W}").spree(vec![
        (
            "{1}",
            vec![TargetSpec::object(ObjectFilter::creature().token(false))],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // Rule 603.7c: the exiled card follows the target in the
                // delayed ability's objects.
                Effect::delayed(
                    DelayedAt::NextEndStep,
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                ),
            ]),
        ),
        (
            "{2}",
            vec![TargetSpec::creature()],
            // "No other creature has greater power": there is no other
            // creature, or the target's power is at least the greatest
            // power among the others (an amount over the others, since a
            // filter can't read the target's power).
            Effect::when(
                Condition::Any(vec![
                    Condition::AmountEquals {
                        amount: count(others()),
                        n: 0,
                    },
                    Condition::AmountAtLeast {
                        amount: Amount::Minus(
                            Box::new(Amount::Quantity {
                                of: Objects::Target(0),
                                what: Quantity::Power,
                            }),
                            Box::new(Amount::Aggregate {
                                over: Objects::Matching(others()),
                                what: Aggregate::GreatestPower,
                            }),
                        ),
                        n: 0,
                    },
                ]),
                Effect::Destroy(Objects::Target(0)),
            ),
        ),
    ])
}
