use crate::helpers::*;
use crate::ids::ELLYN_HARBREEZE_BUSYBODY;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ellyn Harbreeze, Busybody: {T}: Look at the top X cards of your library, where X is the number of tokens you created this turn. Put one of those cards into your hand and the rest on the bottom of your library in a random order.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELLYN_HARBREEZE_BUSYBODY,
        "Ellyn Harbreeze, Busybody",
        "{3}{W}",
        &["Human", "Peasant"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::ChooseABackground])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                // Rules 111.1 / 111.2: the player who creates a token is its
                // owner. A permanent spell's copy becomes a token as it resolves,
                // but isn't created (111.13).
                from: CardSource::TopOfLibraryAmount(Amount::count_this_turn(
                    EventFilter::enters(ObjectFilter::permanent().you_own().token(true))
                        .without(EventPredicate::From(FilterZone::Stack)),
                )),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("{T}: Look at the top X cards of your library, where X is the number of tokens you created this turn. Put one of those cards into your hand and the rest on the bottom of your library in a random order."),
    )
}
