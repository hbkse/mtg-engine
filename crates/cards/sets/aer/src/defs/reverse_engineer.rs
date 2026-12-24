use crate::ids::REVERSE_ENGINEER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Reverse Engineer: Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// Draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REVERSE_ENGINEER, "Reverse Engineer", "{3}{U}{U}")
        .with_ability(Ability::improvise())
        .spell(vec![], Effect::draw(3))
}
