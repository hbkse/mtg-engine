use crate::ids::ENDURING_IDEAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Enduring Ideal: Search your library for an enchantment card, put it onto the battlefield, then shuffle.
// Epic (For the rest of the game, you can't cast spells. At the beginning of each of your upkeeps, copy this spell except for its epic ability.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ENDURING_IDEAL, "Enduring Ideal", "{5}{W}{W}")
        .spell(
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().with_type(CardType::Enchantment),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_keywords(&[Keyword::Epic])
}
