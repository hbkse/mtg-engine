use crate::helpers::*;
use crate::ids::CAPTAIN_RIPLEY_VANCE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Captain Ripley Vance: Whenever you cast your third spell each turn, put a +1/+1 counter on Captain Ripley Vance, then it deals damage equal to its power to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTAIN_RIPLEY_VANCE,
        "Captain Ripley Vance",
        "{2}{R}",
        &["Human", "Pirate"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 3),
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                plus_one_counter_on(Objects::This),
                // Rule 608.2h: its power as it last existed if it has left.
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
            ]),
        )
        .with_text("Whenever you cast your third spell each turn, put a +1/+1 counter on Captain Ripley Vance, then it deals damage equal to its power to any target."),
    )
}
