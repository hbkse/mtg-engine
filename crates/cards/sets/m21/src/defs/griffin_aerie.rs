use crate::helpers::*;
use crate::ids::GRIFFIN_AERIE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};

// Griffin Aerie: At the beginning of your end step, if you gained 3 or more life this turn, create a 2/2 white Griffin creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GRIFFIN_AERIE, "Griffin Aerie", "{1}{W}").with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::AmountAtLeast {
                amount: Amount::life_gained_this_turn(),
                n: 3,
            },
            vec![],
            Effect::create_tokens(token("m21", token_ids::GRIFFIN), 1),
        )
        .with_text("At the beginning of your end step, if you gained 3 or more life this turn, create a 2/2 white Griffin creature token with flying."),
    )
}
