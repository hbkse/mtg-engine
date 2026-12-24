use crate::ids::SAFEHOLD_ELITE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Safehold Elite: Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAFEHOLD_ELITE,
        "Safehold Elite",
        "{1}{G/W}",
        &["Elf", "Scout"],
        2,
        2,
    )
    .with_ability(Ability::persist())
}
