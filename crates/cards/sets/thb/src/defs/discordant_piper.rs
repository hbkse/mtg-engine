use crate::helpers::*;
use crate::ids::DISCORDANT_PIPER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Discordant Piper: When this creature dies, create a 0/1 white Goat creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISCORDANT_PIPER,
        "Discordant Piper",
        "{1}{B}",
        &["Zombie", "Satyr"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached_self()),
            vec![],
            Effect::create_tokens(token("thb", token_ids::GOAT), 1),
        )
        .with_text("When this creature dies, create a 0/1 white Goat creature token."),
    )
}
