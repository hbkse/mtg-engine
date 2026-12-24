use crate::helpers::*;
use crate::ids::DEMONIC_RISING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::turn::Step;

// Demonic Rising: At the beginning of your end step, if you control exactly one creature, create a 5/5 black Demon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEMONIC_RISING, "Demonic Rising", "{3}{B}{B}").with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::You),
            Condition::AmountEquals {
                amount: count(creatures_you_control()),
                n: 1,
            },
            vec![],
            Effect::create_tokens(token("avr", token_ids::DEMON_5_5_BLACK), 1),
        )
        .with_text("At the beginning of your end step, if you control exactly one creature, create a 5/5 black Demon creature token with flying."),
    )
}
