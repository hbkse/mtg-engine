use crate::helpers::*;
use crate::ids::MAYAEL_THE_ANIMA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Mayael the Anima: {3}{R}{G}{W}, {T}: Look at the top five cards of your library. You may put a creature card with power 5 or greater from among them onto the battlefield. Put the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAYAEL_THE_ANIMA,
        "Mayael the Anima",
        "{R}{G}{W}",
        &["Elf", "Shaman"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{3}{R}{G}{W}"), Cost::Tap],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .min_power(5),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        )
        .with_text("{3}{R}{G}{W}, {T}: Look at the top five cards of your library. You may put a creature card with power 5 or greater from among them onto the battlefield. Put the rest on the bottom of your library in any order."),
    )
}
