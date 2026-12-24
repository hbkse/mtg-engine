use crate::helpers::*;
use crate::ids::RUFUS_SHINRA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rufus Shinra: Whenever Rufus Shinra attacks, if you don't control a creature named Darkstar, create Darkstar, a legendary 2/2 white and black Dog creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUFUS_SHINRA, "Rufus Shinra", "{1}{W}{B}", &["Human", "Noble"], 2, 4)
        .legendary()
        .with_ability(
            Ability::triggered_if(
                Trigger::this_attacks(),
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(
                            ObjectFilter::creature().you_control().named("Darkstar"),
                        ),
                        what: Aggregate::Count,
                    },
                    n: 1,
                })),
                vec![],
                // Rule 111.9: "create [name], a legendary ..." is a
                // token with those characteristics and that name.
                Effect::create_tokens(
                    token("fin", token_ids::DARKSTAR),
                    1,
                ),
            )
            .with_text("Whenever Rufus Shinra attacks, if you don't control a creature named Darkstar, create Darkstar, a legendary 2/2 white and black Dog creature token."),
        )
}
