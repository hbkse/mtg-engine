use crate::ids::BASTION_ENFORCER;
use mtg_engine_core::card::CardDefinition;

// Bastion Enforcer: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BASTION_ENFORCER,
        "Bastion Enforcer",
        "{2}{W}",
        &["Dwarf", "Soldier"],
        3,
        2,
    )
}
