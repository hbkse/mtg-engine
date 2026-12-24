use crate::helpers::*;
use crate::ids::MOSSWORT_BRIDGE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Mosswort Bridge: Hideaway 4 (When this land enters, look at the top four cards of your library, exile one face down, then put the rest on the bottom in a random order.)
// This land enters tapped.
// {T}: Add {G}.
// {G}, {T}: You may play the exiled card without paying its mana cost if creatures you control have total power 10 or greater.
pub fn card() -> CardDefinition {
    hideaway_land(
        MOSSWORT_BRIDGE,
        "Mosswort Bridge",
        ManaType::Green,
        "{G}",
        Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(creatures_you_control()),
                what: Aggregate::TotalPower,
            },
            n: 10,
        },
        "{G}, {T}: You may play the exiled card without paying its mana cost if creatures you control have total power 10 or greater.",
    )
}
