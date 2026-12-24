use crate::ids::KROVIKAN_SORCERER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Krovikan Sorcerer: {T}, Discard a nonblack card: Draw a card.
// {T}, Discard a black card: Draw two cards, then discard one of them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KROVIKAN_SORCERER,
        "Krovikan Sorcerer",
        "{2}{U}",
        &["Human", "Wizard", "Sorcerer"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::DiscardMatching(ObjectFilter::card_in_hand().not_color(Color::Black)),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{T}, Discard a nonblack card: Draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::DiscardMatching(ObjectFilter::card_in_hand().color(Color::Black)),
            ],
            vec![],
            // Rules 608.2c / 701.9a: the discard is among the cards drawn
            // this way.
            Effect::seq(vec![
                Effect::draw(2).named("drawn"),
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::card_in_hand().among(Objects::named("drawn")),
                    1,
                )
                .named("chosen"),
                Effect::DiscardObjects(Objects::named("chosen")),
            ]),
        )
        .with_text("{T}, Discard a black card: Draw two cards, then discard one of them."),
    )
}
