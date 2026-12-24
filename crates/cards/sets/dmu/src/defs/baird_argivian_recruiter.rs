use crate::helpers::*;
use crate::ids::BAIRD_ARGIVIAN_RECRUITER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Baird, Argivian Recruiter: At the beginning of your end step, if you control a creature with power greater than its base power, create a 1/1 white Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BAIRD_ARGIVIAN_RECRUITER,
        "Baird, Argivian Recruiter",
        "{R}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::creature().you_control().power_above_base(),
                    ),
                    what: Aggregate::Count,
                },
                n: 1,
            },
            vec![],
            Effect::create_tokens(
                token("dmu", token_ids::SOLDIER_1_1_WHITE),
                1,
            ),
        )
        .with_text("At the beginning of your end step, if you control a creature with power greater than its base power, create a 1/1 white Soldier creature token."),
    )
}
