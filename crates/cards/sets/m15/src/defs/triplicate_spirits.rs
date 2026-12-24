use crate::helpers::*;
use crate::ids::TRIPLICATE_SPIRITS;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Triplicate Spirits: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Create three 1/1 white Spirit creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRIPLICATE_SPIRITS, "Triplicate Spirits", "{4}{W}{W}")
        .with_keywords(&[Convoke])
        .spell(
            vec![],
            Effect::create_tokens(token("m15", token_ids::SPIRIT_1_1_WHITE_FLYING), 3),
        )
}
