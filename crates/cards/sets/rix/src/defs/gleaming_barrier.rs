use crate::helpers::*;
use crate::ids::GLEAMING_BARRIER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Effect;

// Gleaming Barrier: Defender. When this creature dies, create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLEAMING_BARRIER, "Gleaming Barrier", "{2}", &["Wall"], 0, 4)
        .also_type(Artifact)
        .with_keywords(&[Defender])
        .with_ability(Ability::when_dies(Effect::create_tokens(
            token("fdn", token_ids::TREASURE),
            1,
        )).with_text("When this creature dies, create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"))
}
