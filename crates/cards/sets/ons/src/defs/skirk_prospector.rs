use crate::helpers::*;
use crate::ids::SKIRK_PROSPECTOR;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Skirk Prospector: Sacrifice a Goblin: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKIRK_PROSPECTOR,
        "Skirk Prospector",
        "{R}",
        &["Goblin"],
        1,
        1,
    )
    .with_ability(mana_ability(
        vec![Cost::SacrificeMatching(
            ObjectFilter::permanent().subtype("Goblin"),
        )],
        Effect::produce(ManaProduce::Fixed(vec![ManaType::Red])),
    ))
}
