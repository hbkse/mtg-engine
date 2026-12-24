use crate::helpers::*;
use crate::ids::DREAMSCAPE_ARTIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::target::ObjectFilter;

// Dreamscape Artist: {2}{U}, {T}, Discard a card, Sacrifice a land: Search your library for up to two basic land cards, put them onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAMSCAPE_ARTIST,
        "Dreamscape Artist",
        "{1}{U}",
        &["Human", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{U}"),
                Cost::Tap,
                Cost::DiscardCard,
                Cost::SacrificeMatching(
                    ObjectFilter::permanent().with_type(CardType::Land).you_control(),
                ),
            ],
            vec![],
            search_basic_lands(2, CardDestination::Battlefield),
        )
        .with_text("{2}{U}, {T}, Discard a card, Sacrifice a land: Search your library for up to two basic land cards, put them onto the battlefield, then shuffle."),
    )
}
