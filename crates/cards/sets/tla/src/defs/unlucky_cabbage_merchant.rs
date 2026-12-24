use crate::helpers::*;
use crate::ids::UNLUCKY_CABBAGE_MERCHANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Unlucky Cabbage Merchant: When this creature enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Whenever you sacrifice a Food, you may search your library for a basic land card and put it onto the battlefield tapped. If you search your library this way, put this creature on the bottom of its owner's library, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNLUCKY_CABBAGE_MERCHANT,
        "Unlucky Cabbage Merchant",
        "{1}{G}",
        &["Human", "Citizen"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("tla", token_ids::FOOD), 1))
            .with_text("When this creature enters, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent().you_control().subtype("Food")),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    // Rule 701.23a: the search; the shuffle comes after the
                    // creature is put on the bottom (701.24a).
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Library,
                        filter: ObjectFilter::basic_land_card_in_library(),
                        min: 0,
                        max: 1,
                        destination: CardDestination::BattlefieldTapped,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                    Effect::PutIntoLibrary {
                        what: Objects::This,
                        position: LibraryPosition::Bottom,
                    },
                    Effect::Shuffle {
                        player: PlayerRef::Controller,
                    },
                ])),
            },
        )
        .with_text("Whenever you sacrifice a Food, you may search your library for a basic land card and put it onto the battlefield tapped. If you search your library this way, put this creature on the bottom of its owner's library, then shuffle."),
    )
}
