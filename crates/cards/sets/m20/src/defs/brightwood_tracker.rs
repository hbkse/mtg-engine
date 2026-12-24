use crate::helpers::*;
use crate::ids::BRIGHTWOOD_TRACKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Brightwood Tracker: {5}{G}, {T}: Look at the top four cards of your library. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIGHTWOOD_TRACKER,
        "Brightwood Tracker",
        "{3}{G}",
        &["Elf", "Scout"],
        2,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{5}{G}"), Cost::Tap],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("{5}{G}, {T}: Look at the top four cards of your library. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
}
