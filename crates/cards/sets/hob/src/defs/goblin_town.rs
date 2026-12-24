use crate::helpers::*;
use crate::ids::GOBLIN_TOWN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Goblin-town: This land enters tapped.
// {T}: Add {B} or {R}.
// {2}{B}{R}, {T}, Sacrifice this land: Put two +1/+1 counters on target Goblin or Orc you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    sacrifice_for_counters_land(
        GOBLIN_TOWN,
        "Goblin-town",
        [Black, Red],
        "{2}{B}{R}",
        &["Goblin", "Orc"],
        "{2}{B}{R}, {T}, Sacrifice this land: Put two +1/+1 counters on target Goblin or Orc you control. Activate only as a sorcery.",
    )
}
