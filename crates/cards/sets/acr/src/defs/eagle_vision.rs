use crate::ids::EAGLE_VISION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Eagle Vision: Freerunning {1}{U} (You may cast this spell for its freerunning cost if you dealt combat damage to a player this turn with an Assassin or commander.)
// Draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EAGLE_VISION, "Eagle Vision", "{4}{U}")
        .with_ability(Ability::freerunning("{1}{U}"))
        .spell(vec![], Effect::draw(3))
}
