use crate::ids::LORIEN_REVEALED;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Lórien Revealed: Draw three cards.
// Islandcycling {1} ({1}, Discard this card: Search your library for an Island card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LORIEN_REVEALED, "Lórien Revealed", "{3}{U}{U}")
        .spell(vec![], Effect::draw(3))
        .with_ability(Ability::typecycling("Island", "{1}"))
}
