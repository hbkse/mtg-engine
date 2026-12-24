use crate::ids::NARSET_PARTER_OF_VEILS;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Narset, Parter of Veils: Each opponent can't draw more than one card each turn.
// −2: Look at the top four cards of your library. You may reveal a noncreature, nonland card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        NARSET_PARTER_OF_VEILS,
        "Narset, Parter of Veils",
        "{1}{U}{U}",
        "Narset",
        5,
    )
    .legendary()
    // Rules 121.2b / 613.10.
    .with_ability(Ability::Static(StaticAbility::cant_draw_more_than(
        Who::Opponent,
        1,
    )))
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library()
                    .not_type(CardType::Creature)
                    .not_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("−2: Look at the top four cards of your library. You may reveal a noncreature, nonland card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
}
