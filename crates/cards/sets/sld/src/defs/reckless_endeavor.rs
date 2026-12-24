use crate::helpers::*;
use crate::ids::RECKLESS_ENDEAVOR;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Reckless Endeavor: Roll two d12 and choose one result. Reckless Endeavor deals damage equal to that result to each creature. Then create a number of Treasure tokens equal to the other result.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RECKLESS_ENDEAVOR, "Reckless Endeavor", "{5}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::roll_and_choose(2, 12, "that result", "the other result"),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::named("that result"),
            },
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("afr", token_ids::TREASURE),
                Amount::named("the other result"),
            ),
        ]),
    )
}
