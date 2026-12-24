use crate::helpers::*;
use crate::ids::SPINEBITER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Spinebiter: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// You may have this creature assign its combat damage as though it weren't blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPINEBITER,
        "Spinebiter",
        "{4}{G}{G}",
        &["Phyrexian", "Beast"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Infect])
    .with_ability(assigns_damage_as_though_unblocked())
}
