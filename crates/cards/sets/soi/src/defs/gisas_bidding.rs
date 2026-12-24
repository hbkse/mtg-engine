use crate::helpers::*;
use crate::ids::GISAS_BIDDING;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Gisa's Bidding: Create two 2/2 black Zombie creature tokens.
// Madness {2}{B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GISAS_BIDDING, "Gisa's Bidding", "{2}{B}{B}")
        .spell(
            vec![],
            Effect::create_tokens(token("soi", token_ids::ZOMBIE_2_2_BLACK), 2),
        )
        .with_ability(Ability::madness("{2}{B}"))
}
