use crate::ids::LAST_THOUGHTS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Last Thoughts: Draw a card.
// Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that creature deals combat damage to a player, its controller may cast a copy of the encoded card without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LAST_THOUGHTS, "Last Thoughts", "{3}{U}")
        .spell(vec![], Effect::draw(1))
        .cipher()
}
