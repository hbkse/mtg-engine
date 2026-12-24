use crate::helpers::*;
use crate::ids::BUTTERBUR_BREE_INNKEEPER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Butterbur, Bree Innkeeper: At the beginning of your end step, if you don't control a Food, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BUTTERBUR_BREE_INNKEEPER,
        "Butterbur, Bree Innkeeper",
        "{2}{G}{W}",
        &["Human", "Peasant"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            you_control_no("Food"),
            vec![],
            Effect::create_tokens(token("ltr", token_ids::FOOD), 1),
        )
        .with_text("At the beginning of your end step, if you don't control a Food, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
    )
}
