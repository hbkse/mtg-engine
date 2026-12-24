use crate::helpers::*;
use crate::ids::REAP_THE_SEAGRAF;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Reap the Seagraf: Create a 2/2 black Zombie creature token.
// Flashback {4}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REAP_THE_SEAGRAF, "Reap the Seagraf", "{2}{B}")
        .with_ability(Ability::flashback("{4}{U}"))
        .spell(
            vec![],
            Effect::create_tokens(token("dka", token_ids::ZOMBIE_2_2_BLACK), 1),
        )
}
