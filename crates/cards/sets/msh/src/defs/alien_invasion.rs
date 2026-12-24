use crate::helpers::*;
use crate::ids::ALIEN_INVASION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::turn::Step;

// Alien Invasion: At the beginning of combat on your turn, create a 1/1 red Alien creature token with haste and "This token attacks each combat if able." Put a +1/+1 counter on it for each invasion counter on this enchantment, then put an invasion counter on this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ALIEN_INVASION, "Alien Invasion", "{1}{R}{R}{G}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("msh", token_ids::ALIEN_1_1_RED), 1).named("created"),
                Effect::PutCounters {
                    on: Objects::named("created"),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("invasion")),
                    },
                },
                put_counters(Objects::This, named("invasion"), 1),
            ]),
        )
        .with_text("At the beginning of combat on your turn, create a 1/1 red Alien creature token with haste and \"This token attacks each combat if able.\" Put a +1/+1 counter on it for each invasion counter on this enchantment, then put an invasion counter on this enchantment."),
    )
}
