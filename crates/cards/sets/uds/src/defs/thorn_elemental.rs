use crate::helpers::*;
use crate::ids::THORN_ELEMENTAL;
use mtg_engine_core::card::CardDefinition;

// Thorn Elemental: You may have this creature assign its combat damage as though it weren't blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THORN_ELEMENTAL,
        "Thorn Elemental",
        "{5}{G}{G}",
        &["Elemental"],
        7,
        7,
    )
    .with_ability(assigns_damage_as_though_unblocked())
}
