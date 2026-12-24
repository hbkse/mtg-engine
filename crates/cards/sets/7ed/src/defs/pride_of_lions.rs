use crate::helpers::*;
use crate::ids::PRIDE_OF_LIONS;
use mtg_engine_core::card::CardDefinition;

// Pride of Lions: You may have this creature assign its combat damage as though it weren't blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIDE_OF_LIONS,
        "Pride of Lions",
        "{3}{G}{G}",
        &["Cat"],
        4,
        4,
    )
    .with_ability(assigns_damage_as_though_unblocked())
}
