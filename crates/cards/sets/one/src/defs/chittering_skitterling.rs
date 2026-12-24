use crate::helpers::*;
use crate::ids::CHITTERING_SKITTERLING;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Chittering Skitterling: Corrupted — Sacrifice an artifact or creature: Draw a card. Activate only if an opponent has three or more poison counters and only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHITTERING_SKITTERLING,
        "Chittering Skitterling",
        "{2}{B}",
        &["Phyrexian", "Rat"],
        1,
        4,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            once_per_turn: true,
            condition: Some(corrupted()),
            ..ActivatedAbility::new(
                vec![Cost::SacrificeMatching(artifact_or_creature())],
                vec![],
                Effect::draw(1),
            )
        })
        .with_text("Corrupted — Sacrifice an artifact or creature: Draw a card. Activate only if an opponent has three or more poison counters and only once each turn."),
    )
}
