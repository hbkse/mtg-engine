use crate::helpers::*;
use crate::ids::SPINEROCK_KNOLL;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::mana::ManaType;

// Spinerock Knoll: Hideaway 4 (When this land enters, look at the top four cards of your library, exile one face down, then put the rest on the bottom in a random order.)
// This land enters tapped.
// {T}: Add {R}.
// {R}, {T}: You may play the exiled card without paying its mana cost if an opponent was dealt 7 or more damage this turn.
pub fn card() -> CardDefinition {
    hideaway_land(
        SPINEROCK_KNOLL,
        "Spinerock Knoll",
        ManaType::Red,
        "{R}",
        // All damage dealt to an opponent this turn, from any source.
        Condition::AmountAtLeast {
            amount: Amount::SumEvents {
                event: EventFilter::new(EventKind::DamageDealt).by(Who::Opponent),
                window: Window::ThisTurn,
            },
            n: 7,
        },
        "{R}, {T}: You may play the exiled card without paying its mana cost if an opponent was dealt 7 or more damage this turn.",
    )
}
