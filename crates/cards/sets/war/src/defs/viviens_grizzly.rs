use crate::helpers::*;
use crate::ids::VIVIENS_GRIZZLY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Vivien's Grizzly: {3}{G}: Look at the top card of your library. If it's a creature or planeswalker card, you may reveal it and put it into your hand. If you don't put the card into your hand, put it on the bottom of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIVIENS_GRIZZLY,
        "Vivien's Grizzly",
        "{2}{G}",
        &["Bear", "Spirit"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}")],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(1),
                filter: ObjectFilter::card_in_library()
                    .any_type(&[CardType::Creature, CardType::Planeswalker]),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("{3}{G}: Look at the top card of your library. If it's a creature or planeswalker card, you may reveal it and put it into your hand. If you don't put the card into your hand, put it on the bottom of your library."),
    )
}
