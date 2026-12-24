use crate::helpers::*;
use crate::ids::SHARLAYAN_NATION_OF_SCHOLARS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Blue, White};

// Sharlayan, Nation of Scholars: This land enters tapped.
// {T}: Add {W} or {U}.
pub fn card() -> CardDefinition {
    town(
        SHARLAYAN_NATION_OF_SCHOLARS,
        "Sharlayan, Nation of Scholars",
        [White, Blue],
    )
}
