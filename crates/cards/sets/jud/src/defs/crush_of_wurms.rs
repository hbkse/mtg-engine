use crate::helpers::*;
use crate::ids::CRUSH_OF_WURMS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Crush of Wurms: Create three 6/6 green Wurm creature tokens.
// Flashback {9}{G}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRUSH_OF_WURMS, "Crush of Wurms", "{6}{G}{G}{G}")
        .spell(
            vec![],
            Effect::create_tokens(token("m12", token_ids::WURM_6_6_GREEN), 3),
        )
        .with_ability(Ability::flashback("{9}{G}{G}{G}"))
}
