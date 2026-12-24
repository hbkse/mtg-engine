use crate::ids::MENG_HUOS_HORDE;
use mtg_engine_core::card::CardDefinition;

// Meng Huo's Horde: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MENG_HUOS_HORDE,
        "Meng Huo's Horde",
        "{4}{G}",
        &["Human", "Soldier"],
        4,
        5,
    )
}
