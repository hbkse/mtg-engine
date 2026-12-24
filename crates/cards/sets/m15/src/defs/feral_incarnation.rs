use crate::helpers::*;
use crate::ids::FERAL_INCARNATION;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Feral Incarnation: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Create three 3/3 green Beast creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FERAL_INCARNATION, "Feral Incarnation", "{8}{G}")
        .with_keywords(&[Convoke])
        .spell(
            vec![],
            Effect::create_tokens(token("m15", token_ids::BEAST_3_3_GREEN), 3),
        )
}
