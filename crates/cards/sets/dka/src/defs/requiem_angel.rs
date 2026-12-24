use crate::helpers::*;
use crate::ids::REQUIEM_ANGEL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Requiem Angel: Flying
// Whenever another non-Spirit creature you control dies, create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(REQUIEM_ANGEL, "Requiem Angel", "{5}{W}", &["Angel"], 5, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().other().not_subtype("Spirit")),
                vec![],
                Effect::create_tokens(token("dka", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
            )
            .with_text("Whenever another non-Spirit creature you control dies, create a 1/1 white Spirit creature token with flying."),
        )
}
