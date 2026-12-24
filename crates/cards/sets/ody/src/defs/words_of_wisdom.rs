use crate::ids::WORDS_OF_WISDOM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Words of Wisdom: You draw two cards, then each other player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WORDS_OF_WISDOM, "Words of Wisdom", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2),
            Effect::DrawCards {
                player: PlayerRef::EachOpponent,
                count: Amount::Fixed(1),
            },
        ]),
    )
}
