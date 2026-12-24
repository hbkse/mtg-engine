use crate::helpers::*;
use crate::ids::WRANGLER_OF_THE_DAMNED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wrangler of the Damned: Flash
// At the beginning of your end step, if you haven't cast a spell from your hand this turn, create a 2/2 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WRANGLER_OF_THE_DAMNED,
        "Wrangler of the Damned",
        "{3}{W}{U}",
        &["Human", "Soldier"],
        1,
        4,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            no_spell_from_hand_this_turn(),
            vec![],
            Effect::create_tokens(token("otj", token_ids::SPIRIT_2_2_WHITE_FLYING), 1),
        )
        .with_text("At the beginning of your end step, if you haven't cast a spell from your hand this turn, create a 2/2 white Spirit creature token with flying."),
    )
}
