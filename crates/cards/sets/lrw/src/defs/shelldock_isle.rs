use crate::helpers::*;
use crate::ids::SHELLDOCK_ISLE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Shelldock Isle: Hideaway 4 (When this land enters, look at the top four cards of your library, exile one face down, then put the rest on the bottom in a random order.)
// This land enters tapped.
// {T}: Add {U}.
// {U}, {T}: You may play the exiled card without paying its mana cost if a library has twenty or fewer cards in it.
pub fn card() -> CardDefinition {
    hideaway_land(
        SHELLDOCK_ISLE,
        "Shelldock Isle",
        ManaType::Blue,
        "{U}",
        // Which library doesn't matter; it applies once.
        Condition::ForAnyPlayer {
            players: PlayerRef::EachPlayer,
            condition: Box::new(Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::card_in_library().owned_by(ControllerFilter::ThatPlayer),
                ),
                n: 21,
            }))),
        },
        "{U}, {T}: You may play the exiled card without paying its mana cost if a library has twenty or fewer cards in it.",
    )
}
