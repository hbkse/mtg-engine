use crate::helpers::*;
use crate::ids::SATYRS_CUNNING;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Satyr's Cunning: Create a 1/1 red Satyr creature token with "This token can't block."
// Escape—{2}{R}, Exile two other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SATYRS_CUNNING, "Satyr's Cunning", "{R}")
        .with_ability(Ability::escape("{2}{R}", 2))
        .spell(
            vec![],
            Effect::create_tokens(token("thb", token_ids::SATYR_1_1_RED), 1),
        )
}
