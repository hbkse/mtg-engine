use crate::helpers::*;
use crate::ids::PRINCE_IMRAHIL_THE_FAIR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Prince Imrahil the Fair: Whenever you draw your second card each turn, create a 1/1 white Human Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRINCE_IMRAHIL_THE_FAIR,
        "Prince Imrahil the Fair",
        "{W}{U}",
        &["Human", "Noble"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::create_tokens(token("ltr", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1),
        )
        .with_text("Whenever you draw your second card each turn, create a 1/1 white Human Soldier creature token."),
    )
}
