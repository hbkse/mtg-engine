use crate::ids::NIV_MIZZET_REBORN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, Together};

// Niv-Mizzet Reborn: Flying
// When Niv-Mizzet enters, reveal the top ten cards of your library. For each color pair, choose a card that's exactly those colors from among them. Put the chosen cards into your hand and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let colors = [
        Color::White,
        Color::Blue,
        Color::Black,
        Color::Red,
        Color::Green,
    ];
    let mut pairs = vec![];
    for i in 0..colors.len() {
        for j in (i + 1)..colors.len() {
            pairs.push(
                ObjectFilter::card_in_library()
                    .with(Predicate::Color(vec![colors[i]]))
                    .with(Predicate::Color(vec![colors[j]]))
                    .exactly_two_colors(),
            );
        }
    }
    CardDefinition::creature(
        NIV_MIZZET_REBORN,
        "Niv-Mizzet Reborn",
        "{W}{U}{B}{R}{G}",
        &["Dragon", "Avatar"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::reveal_top(Amount::Fixed(10)),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(10),
                filter: ObjectFilter::in_zone(FilterZone::Library).any_of(pairs.clone()),
                // Not "you may": as many as can be chosen (608.2d, 609.3).
                min: 10,
                max: 10,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![Together::EachMatchesADifferent(pairs)],
            },
        ]))
        .with_text("When Niv-Mizzet enters, reveal the top ten cards of your library. For each color pair, choose a card that's exactly those colors from among them. Put the chosen cards into your hand and the rest on the bottom of your library in a random order."),
    )
}
