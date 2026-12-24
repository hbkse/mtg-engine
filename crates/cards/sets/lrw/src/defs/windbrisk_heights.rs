use crate::helpers::*;
use crate::ids::WINDBRISK_HEIGHTS;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Windbrisk Heights: Hideaway 4 (When this land enters, look at the top four cards of your library, exile one face down, then put the rest on the bottom in a random order.)
// This land enters tapped.
// {T}: Add {W}.
// {W}, {T}: You may play the exiled card without paying its mana cost if you attacked with three or more creatures this turn.
pub fn card() -> CardDefinition {
    hideaway_land(
        WINDBRISK_HEIGHTS,
        "Windbrisk Heights",
        ManaType::White,
        "{W}",
        Condition::attacked_with_creatures_this_turn(3),
        "{W}, {T}: You may play the exiled card without paying its mana cost if you attacked with three or more creatures this turn.",
    )
}
