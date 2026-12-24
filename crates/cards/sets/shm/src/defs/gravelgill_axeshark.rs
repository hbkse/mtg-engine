use crate::ids::GRAVELGILL_AXESHARK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Gravelgill Axeshark: Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAVELGILL_AXESHARK,
        "Gravelgill Axeshark",
        "{4}{U/B}",
        &["Merfolk", "Soldier"],
        3,
        3,
    )
    .with_ability(Ability::persist())
}
