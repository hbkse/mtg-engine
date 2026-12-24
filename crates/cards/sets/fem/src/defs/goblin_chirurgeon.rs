use crate::ids::GOBLIN_CHIRURGEON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goblin Chirurgeon: Sacrifice a Goblin: Regenerate target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_CHIRURGEON,
        "Goblin Chirurgeon",
        "{R}",
        &["Goblin", "Shaman"],
        0,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Goblin").you_control(),
            )],
            vec![TargetSpec::creature()],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("Sacrifice a Goblin: Regenerate target creature."),
    )
}
