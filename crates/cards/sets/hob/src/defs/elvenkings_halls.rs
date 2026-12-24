use crate::helpers::*;
use crate::ids::ELVENKINGS_HALLS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Elvenking's Halls: This land enters tapped.
// {T}: Add {G} or {U}.
// {2}{G}{U}, {T}, Sacrifice this land: Put two +1/+1 counters on target Elf you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    sacrifice_for_counters_land(
        ELVENKINGS_HALLS,
        "Elvenking's Halls",
        [Green, Blue],
        "{2}{G}{U}",
        &["Elf"],
        "{2}{G}{U}, {T}, Sacrifice this land: Put two +1/+1 counters on target Elf you control. Activate only as a sorcery.",
    )
}
