use crate::helpers::*;
use crate::ids::RESPLENDENT_ANGEL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::turn::Step;

// Resplendent Angel: Flying
// At the beginning of each end step, if you gained 5 or more life this turn, create a 4/4 white Angel creature token with flying and vigilance.
// {3}{W}{W}{W}: Until end of turn, this creature gets +2/+2 and gains lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESPLENDENT_ANGEL,
        "Resplendent Angel",
        "{1}{W}{W}",
        &["Angel"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        // Rule 603.4: an intervening "if", checked as it triggers and as it
        // resolves.
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::AmountAtLeast {
                amount: Amount::life_gained_this_turn(),
                n: 5,
            },
            vec![],
            Effect::create_tokens(
                token("m19", token_ids::ANGEL_4_4_WHITE_FLYING_VIGILANCE),
                1,
            ),
        )
        .with_text("At the beginning of each end step, if you gained 5 or more life this turn, create a 4/4 white Angel creature token with flying and vigilance."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}{W}{W}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(2, 2),
                Effect::gain_keyword(Objects::This, Lifelink),
            ]),
        )
        .with_text("{3}{W}{W}{W}: Until end of turn, this creature gets +2/+2 and gains lifelink."),
    )
}
