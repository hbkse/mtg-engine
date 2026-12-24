use crate::ids::AN_UNEARTHLY_CHILD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// An Unearthly Child: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II, III — Reveal cards from the top of your library until you reveal a Doctor card, a card with doctor's companion, or a Vehicle card. Put that card into your hand and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let in_library = ObjectFilter::card_in_library;
    CardDefinition::saga(AN_UNEARTHLY_CHILD, "An Unearthly Child", "{1}{U}{U}").with_ability(
        Ability::chapter(
            &[1, 2, 3],
            vec![],
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: in_library().any_of(vec![
                    in_library().subtype("Doctor"),
                    in_library().with_keyword(Keyword::DoctorsCompanion),
                    in_library().subtype("Vehicle"),
                ]),
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                count: None,
                choose: None,
            },
        )
        .with_text("I, II, III — Reveal cards from the top of your library until you reveal a Doctor card, a card with doctor's companion, or a Vehicle card. Put that card into your hand and the rest on the bottom of your library in a random order."),
    )
}
