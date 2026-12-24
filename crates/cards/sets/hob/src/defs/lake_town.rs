use crate::helpers::*;
use crate::ids::LAKE_TOWN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Lake-town: This land enters tapped.
// {T}: Add {W} or {U}.
// {2}{W}{U}, {T}, Sacrifice this land: Put two +1/+1 counters on target Human you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    sacrifice_for_counters_land(
        LAKE_TOWN,
        "Lake-town",
        [White, Blue],
        "{2}{W}{U}",
        &["Human"],
        "{2}{W}{U}, {T}, Sacrifice this land: Put two +1/+1 counters on target Human you control. Activate only as a sorcery.",
    )
}
