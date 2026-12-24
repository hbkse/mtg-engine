use crate::helpers::*;
use crate::ids::TIDAL_COURIER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Tidal Courier: When this creature enters, reveal the top four cards of your library. Put all Merfolk cards revealed this way into your hand and the rest on the bottom of your library in any order.
// {3}{U}: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TIDAL_COURIER, "Tidal Courier", "{3}{U}", &["Merfolk"], 1, 2)
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(4)),
                }),
                // "All": the minimum is capped at the candidates.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(4),
                    filter: ObjectFilter::card_in_library().subtype("Merfolk"),
                    min: u32::MAX,
                    max: u32::MAX,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryAnyOrder,
                    together: vec![],
                },
            ]))
            .with_text("When this creature enters, reveal the top four cards of your library. Put all Merfolk cards revealed this way into your hand and the rest on the bottom of your library in any order."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}{U}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            )
            .with_text("{3}{U}: This creature gains flying until end of turn."),
        )
}
