use crate::helpers::*;
use crate::ids::ENTERPRISING_SCALLYWAG;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Enterprising Scallywag: At the beginning of your end step, if you descended this turn, create a Treasure token. (You descended if a permanent card was put into your graveyard from anywhere.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENTERPRISING_SCALLYWAG,
        "Enterprising Scallywag",
        "{1}{R}",
        &["Goblin", "Pirate"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::descended_this_turn(),
            vec![],
            Effect::create_tokens(token("lci", token_ids::TREASURE), 1),
        )
        .with_text("At the beginning of your end step, if you descended this turn, create a Treasure token."),
    )
}
