use crate::helpers::*;
use crate::ids::GHASTLY_DISCOVERY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ghastly Discovery: Draw two cards, then discard a card.
// Conspire (As you cast this spell, you may tap two untapped creatures you control that share a color with it. When you do, copy it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GHASTLY_DISCOVERY, "Ghastly Discovery", "{2}{U}")
        .spell(vec![], Effect::seq(vec![Effect::draw(2), discard(1)]))
        .with_ability(Ability::conspire())
}
