use crate::helpers::*;
use crate::ids::ROILING_DRAGONSTORM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Roiling Dragonstorm: When this enchantment enters, draw two cards, then discard a card.
// When a Dragon you control enters, return this enchantment to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ROILING_DRAGONSTORM, "Roiling Dragonstorm", "{1}{U}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![Effect::draw(2), discard(1)]))
                .with_text("When this enchantment enters, draw two cards, then discard a card."),
        )
        .with_ability(dragonstorm_return())
}
