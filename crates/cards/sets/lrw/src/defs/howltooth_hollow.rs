use crate::helpers::*;
use crate::ids::HOWLTOOTH_HOLLOW;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Howltooth Hollow: Hideaway 4 (When this land enters, look at the top four cards of your library, exile one face down, then put the rest on the bottom in a random order.)
// This land enters tapped.
// {T}: Add {B}.
// {B}, {T}: You may play the exiled card without paying its mana cost if each player has no cards in hand.
pub fn card() -> CardDefinition {
    hideaway_land(
        HOWLTOOTH_HOLLOW,
        "Howltooth Hollow",
        ManaType::Black,
        "{B}",
        Condition::Not(Box::new(Condition::ForAnyPlayer {
            players: PlayerRef::EachPlayer,
            condition: Box::new(Condition::AmountAtLeast {
                amount: count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer)),
                n: 1,
            }),
        })),
        "{B}, {T}: You may play the exiled card without paying its mana cost if each player has no cards in hand.",
    )
}
