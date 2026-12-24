use crate::helpers::*;
use crate::ids::MAD_RATTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mad Ratter: Whenever you draw your second card each turn, create two 1/1 black Rat creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAD_RATTER, "Mad Ratter", "{3}{R}", &["Goblin"], 1, 2).with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::create_tokens(token("eld", token_ids::RAT_1_1_BLACK), 2),
        )
        .with_text("Whenever you draw your second card each turn, create two 1/1 black Rat creature tokens."),
    )
}
