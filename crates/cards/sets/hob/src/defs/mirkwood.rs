use crate::helpers::*;
use crate::ids::MIRKWOOD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Mirkwood: This land enters tapped.
// {T}: Add {B} or {G}.
// {2}{B}{G}, {T}, Sacrifice this land: Put two +1/+1 counters on target Bear, Spider, or Wolf you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    sacrifice_for_counters_land(
        MIRKWOOD,
        "Mirkwood",
        [Black, Green],
        "{2}{B}{G}",
        &["Bear", "Spider", "Wolf"],
        "{2}{B}{G}, {T}, Sacrifice this land: Put two +1/+1 counters on target Bear, Spider, or Wolf you control. Activate only as a sorcery.",
    )
}
