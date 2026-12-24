use crate::helpers::*;
use crate::ids::LINGERING_SOULS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Lingering Souls: Create two 1/1 white Spirit creature tokens with flying.
// Flashback {1}{B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LINGERING_SOULS, "Lingering Souls", "{2}{W}")
        .with_ability(Ability::flashback("{1}{B}"))
        .spell(
            vec![],
            Effect::create_tokens(token("dka", token_ids::SPIRIT_1_1_WHITE_FLYING), 2),
        )
}
