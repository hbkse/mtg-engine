use crate::helpers::*;
use crate::ids::FAITHLESS_SALVAGING;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Faithless Salvaging: Discard a card, then draw a card.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FAITHLESS_SALVAGING, "Faithless Salvaging", "{1}{R}")
        .with_keywords(&[Keyword::Rebound])
        // Ruling: the card is drawn even if none was discarded.
        .spell(vec![], Effect::seq(vec![discard(1), Effect::draw(1)]))
}
