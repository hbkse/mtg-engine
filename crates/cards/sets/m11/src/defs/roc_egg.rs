use crate::helpers::*;
use crate::ids::ROC_EGG;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Roc Egg: Defender (This creature can't attack.)
// When this creature dies, create a 3/3 white Bird creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROC_EGG, "Roc Egg", "{2}{W}", &["Bird", "Egg"], 0, 3)
        .with_keywords(&[Defender])
        .with_ability(
            Ability::when_dies(Effect::create_tokens(
                token("m11", token_ids::BIRD_3_3_WHITE_FLYING),
                1,
            ))
            .with_text(
                "When this creature dies, create a 3/3 white Bird creature token with flying.",
            ),
        )
}
