use crate::ids::GLIMPSE_OF_FREEDOM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Glimpse of Freedom: Draw a card.
// Escape—{2}{U}, Exile five other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(GLIMPSE_OF_FREEDOM, "Glimpse of Freedom", "{1}{U}")
        .spell(vec![], Effect::draw(1))
        .with_ability(Ability::escape("{2}{U}", 5))
}
