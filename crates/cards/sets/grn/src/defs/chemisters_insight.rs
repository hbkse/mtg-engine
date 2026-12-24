use crate::ids::CHEMISTERS_INSIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Chemister's Insight: Draw two cards.
// Jump-start (You may cast this card from your graveyard by discarding a card in addition to paying its other costs. Then exile this card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHEMISTERS_INSIGHT, "Chemister's Insight", "{3}{U}")
        .with_ability(Ability::jump_start())
        .spell(vec![], Effect::draw(2))
}
