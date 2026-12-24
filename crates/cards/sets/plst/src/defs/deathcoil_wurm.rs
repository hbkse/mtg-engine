use crate::helpers::*;
use crate::ids::DEATHCOIL_WURM;
use mtg_engine_core::card::CardDefinition;

// Deathcoil Wurm: You may have this creature assign its combat damage as though it weren't blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHCOIL_WURM,
        "Deathcoil Wurm",
        "{6}{G}{G}",
        &["Wurm"],
        7,
        6,
    )
    .with_ability(assigns_damage_as_though_unblocked())
}
