use crate::ids::DUSKMANTLE_PROWLER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Duskmantle Prowler: Haste (This creature can attack and {T} as soon as it comes under your control.)
// Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUSKMANTLE_PROWLER,
        "Duskmantle Prowler",
        "{3}{B}",
        &["Vampire", "Rogue"],
        2,
        2,
    )
    .with_keywords(&[Haste])
    .with_ability(Ability::exalted())
}
