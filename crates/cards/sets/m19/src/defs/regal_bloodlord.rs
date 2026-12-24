use crate::helpers::*;
use crate::ids::REGAL_BLOODLORD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::turn::Step;

// Regal Bloodlord: Flying
// At the beginning of each end step, if you gained life this turn, create a 1/1 black Bat creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REGAL_BLOODLORD,
        "Regal Bloodlord",
        "{3}{W}{B}",
        &["Vampire", "Soldier"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            gained_life_this_turn(),
            vec![],
            Effect::create_tokens(token("m19", token_ids::BAT_1_1_BLACK), 1),
        )
        .with_text("At the beginning of each end step, if you gained life this turn, create a 1/1 black Bat creature token with flying."),
    )
}
