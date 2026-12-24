use crate::helpers::*;
use crate::ids::FORUM_OF_AMITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Forum of Amity: This land enters tapped.
// {T}: Add {W} or {B}.
// {2}{W}{B}, {T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    surveil_land(
        FORUM_OF_AMITY,
        "Forum of Amity",
        [White, Black],
        "{2}{W}{B}",
    )
}
