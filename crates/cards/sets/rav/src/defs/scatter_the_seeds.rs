use crate::helpers::*;
use crate::ids::SCATTER_THE_SEEDS;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Scatter the Seeds: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Create three 1/1 green Saproling creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCATTER_THE_SEEDS, "Scatter the Seeds", "{3}{G}{G}")
        .with_keywords(&[Keyword::Convoke])
        .spell(
            vec![],
            Effect::create_tokens(token("rav", token_ids::SAPROLING), 3),
        )
}
