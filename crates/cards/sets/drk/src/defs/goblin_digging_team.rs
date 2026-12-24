use crate::ids::GOBLIN_DIGGING_TEAM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goblin Digging Team: {T}, Sacrifice this creature: Destroy target Wall.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_DIGGING_TEAM,
        "Goblin Digging Team",
        "{R}",
        &["Goblin"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Wall"),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{T}, Sacrifice this creature: Destroy target Wall."),
    )
}
