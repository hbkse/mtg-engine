use crate::ids::RADICAL_IDEA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Radical Idea: Draw a card.
// Jump-start (You may cast this card from your graveyard by discarding a card in addition to paying its other costs. Then exile this card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(RADICAL_IDEA, "Radical Idea", "{1}{U}")
        .with_ability(Ability::jump_start())
        .spell(vec![], Effect::draw(1))
}
