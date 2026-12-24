use crate::helpers::*;
use crate::ids::LUMINARCH_ASCENSION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::turn::Step;

// Luminarch Ascension: At the beginning of each opponent's end step, if you didn't lose life this turn, you may put a quest counter on this enchantment. (Damage causes loss of life.)
// {1}{W}: Create a 4/4 white Angel creature token with flying. Activate only if this enchantment has four or more quest counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LUMINARCH_ASCENSION, "Luminarch Ascension", "{1}{W}")
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Opponent),
                Condition::Not(Box::new(Condition::happened_this_turn(
                    EventFilter::life_lost(Who::You),
                ))),
                vec![],
                Effect::Optional {
                    effect: Box::new(put_counters(Objects::This, named("quest"), 1)),
                },
            )
            .with_text("At the beginning of each opponent's end step, if you didn't lose life this turn, you may put a quest counter on this enchantment. (Damage causes loss of life.)"),
        )
        .with_ability(
            activated(
                vec![mana("{1}{W}")],
                vec![],
                Effect::create_tokens(token("zen", token_ids::ANGEL_4_4_WHITE_FLYING), 1),
                false,
                false,
                Some(Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("quest")),
                    },
                    n: 4,
                }),
            )
            .with_text("{1}{W}: Create a 4/4 white Angel creature token with flying. Activate only if this enchantment has four or more quest counters on it."),
        )
}
