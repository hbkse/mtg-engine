use crate::ids::LOTUSLIGHT_DANCERS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Lotuslight Dancers: Lifelink
// When this creature enters, search your library for a black card, a green card, and a blue card. Put those cards into your graveyard, then shuffle.
pub fn card() -> CardDefinition {
    let of = |c: Color| ObjectFilter::card_in_library().color(c);
    CardDefinition::creature(
        LOTUSLIGHT_DANCERS,
        "Lotuslight Dancers",
        "{2}{B}{G}{U}",
        &["Zombie", "Bard"],
        3,
        6,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            // Rule 701.23h: one search for cards of different descriptions;
            // a card of two of the colours fills only one of them.
            Effect::search_library_for_each(
                vec![of(Color::Black), of(Color::Green), of(Color::Blue)],
                CardDestination::Graveyard,
            ),
        )
        .with_text("When this creature enters, search your library for a black card, a green card, and a blue card. Put those cards into your graveyard, then shuffle."),
    )
}
