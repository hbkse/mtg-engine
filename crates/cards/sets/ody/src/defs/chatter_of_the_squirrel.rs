use crate::helpers::*;
use crate::ids::CHATTER_OF_THE_SQUIRREL;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Chatter of the Squirrel: Create a 1/1 green Squirrel creature token.
// Flashback {1}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHATTER_OF_THE_SQUIRREL, "Chatter of the Squirrel", "{G}")
        .spell(
            vec![],
            Effect::create_tokens(token("pcy", token_ids::SQUIRREL), 1),
        )
        .with_ability(Ability::flashback("{1}{G}"))
}
