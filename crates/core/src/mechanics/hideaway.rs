//! Hideaway (keyword ability 702.75).
//!
//! Rule 702.75a: "Hideaway N" means "When this permanent enters, look at
//! the top N cards of your library. Exile one of them face down and put
//! the rest on the bottom of your library in a random order. The exiled
//! card gains 'The player who controls the permanent that exiled this card
//! may look at this card in the exile zone.'"
//!
//! How it's built: a triggered ability (`Ability::hideaway`) whose effect
//! is a `ChooseCards` over the top N cards with the destination
//! `CardDestination::Hideaway`: the card is exiled face down (406.3) with
//! the permanent (607.2a), so the permanent's linked abilities ("play the
//! exiled card") find it as `Objects::ExiledWithThis`, and it's marked
//! `GameObject::hidden_away`, which `GameState::visible_to` reads for the
//! look permission. The rest go to the bottom in a random order.
//! 702.75b (old "Hideaway" without a number) is Oracle errata only.

use crate::ability::{Ability, Trigger};
use crate::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use crate::target::ObjectFilter;

impl Ability {
    /// Hideaway N (rule 702.75a), with its text ("Hideaway N").
    pub fn hideaway(n: u32) -> Ability {
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryOf {
                    of: PlayerRef::Controller,
                    count: n,
                },
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hideaway,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text(&format!("Hideaway {n}"))
    }
}
