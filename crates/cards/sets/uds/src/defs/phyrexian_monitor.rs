use crate::helpers::*;
use crate::ids::PHYREXIAN_MONITOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Phyrexian Monitor: {B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_MONITOR,
        "Phyrexian Monitor",
        "{3}{B}",
        &["Phyrexian", "Skeleton"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{B}: Regenerate this creature."),
    )
}
