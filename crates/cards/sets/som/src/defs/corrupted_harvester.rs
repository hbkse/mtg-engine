use crate::helpers::*;
use crate::ids::CORRUPTED_HARVESTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Corrupted Harvester: {B}, Sacrifice a creature: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORRUPTED_HARVESTER,
        "Corrupted Harvester",
        "{4}{B}{B}",
        &["Phyrexian", "Horror"],
        6,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{B}"),
                Cost::SacrificeMatching(ObjectFilter::creature()),
            ],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{B}, Sacrifice a creature: Regenerate this creature."),
    )
}
