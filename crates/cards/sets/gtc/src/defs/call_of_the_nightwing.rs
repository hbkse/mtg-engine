use crate::helpers::*;
use crate::ids::CALL_OF_THE_NIGHTWING;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Call of the Nightwing: Create a 1/1 blue and black Horror creature token with flying.
// Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that creature deals combat damage to a player, its controller may cast a copy of the encoded card without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CALL_OF_THE_NIGHTWING, "Call of the Nightwing", "{2}{U}{B}")
        .spell(
            vec![],
            Effect::create_tokens(token("gtc", token_ids::HORROR_1_1_BLUE_BLACK), 1),
        )
        .cipher()
}
