use crate::helpers::*;
use crate::ids::PESTBROOD_SLOTH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Pestbrood Sloth: Reach
// When this creature dies, create two 1/1 black and green Pest creature tokens with "Whenever this token attacks, you gain 1 life."
pub fn card() -> CardDefinition {
    CardDefinition::creature(PESTBROOD_SLOTH, "Pestbrood Sloth", "{3}{G}", &["Plant", "Sloth"], 4, 4)
        .with_keywords(&[Reach])
        .with_ability(
            Ability::when_dies(Effect::create_tokens(token("sos", token_ids::PEST_1_1_BLACK_GREEN_WHENEVER_THIS_TOKEN_ATTACKS), 2))
                .with_text("When this creature dies, create two 1/1 black and green Pest creature tokens with \"Whenever this token attacks, you gain 1 life.\""),
        )
}
