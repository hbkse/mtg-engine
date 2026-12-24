use crate::helpers::*;
use crate::ids::IRON_HILLS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Iron Hills: This land enters tapped.
// {T}: Add {R} or {W}.
// {2}{R}{W}, {T}, Sacrifice this land: Put two +1/+1 counters on target Dwarf you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    sacrifice_for_counters_land(
        IRON_HILLS,
        "Iron Hills",
        [Red, White],
        "{2}{R}{W}",
        &["Dwarf"],
        "{2}{R}{W}, {T}, Sacrifice this land: Put two +1/+1 counters on target Dwarf you control. Activate only as a sorcery.",
    )
}
