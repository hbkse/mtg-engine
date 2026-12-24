use crate::helpers::*;
use crate::ids::JEWEL_EYED_COBRA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Jewel-Eyed Cobra: Deathtouch
// When this creature dies, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JEWEL_EYED_COBRA,
        "Jewel-Eyed Cobra",
        "{2}{G}",
        &["Snake"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::when_dies(Effect::create_tokens(token("mh2", token_ids::TREASURE), 1))
            .with_text("When this creature dies, create a Treasure token."),
    )
}
