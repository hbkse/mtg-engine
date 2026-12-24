use crate::helpers::*;
use crate::ids::ANGELIC_ACCORD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::turn::Step;

// Angelic Accord: At the beginning of each end step, if you gained 4 or more life this turn, create a 4/4 white Angel creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ANGELIC_ACCORD, "Angelic Accord", "{3}{W}").with_ability(
        // Rule 603.4: an intervening "if", checked as it triggers and as it
        // resolves.
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::AmountAtLeast {
                amount: Amount::life_gained_this_turn(),
                n: 4,
            },
            vec![],
            Effect::create_tokens(token("m14", token_ids::ANGEL_4_4_WHITE_FLYING), 1),
        )
        .with_text("At the beginning of each end step, if you gained 4 or more life this turn, create a 4/4 white Angel creature token with flying."),
    )
}
