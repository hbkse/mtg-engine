use crate::helpers::*;
use crate::ids::STRIKE_IT_RICH;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Strike It Rich: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Flashback {2}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STRIKE_IT_RICH, "Strike It Rich", "{R}")
        .spell(
            vec![],
            Effect::create_tokens(token("mh2", token_ids::TREASURE), 1),
        )
        .with_ability(Ability::flashback("{2}{R}"))
}
