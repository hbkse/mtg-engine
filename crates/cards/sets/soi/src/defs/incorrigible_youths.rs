use crate::ids::INCORRIGIBLE_YOUTHS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Incorrigible Youths: Haste (This creature can attack and {T} as soon as it comes under your control.)
// Madness {2}{R} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INCORRIGIBLE_YOUTHS,
        "Incorrigible Youths",
        "{3}{R}{R}",
        &["Vampire"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Haste])
    // Rules 702.35a-b.
    .with_ability(Ability::madness("{2}{R}"))
}
