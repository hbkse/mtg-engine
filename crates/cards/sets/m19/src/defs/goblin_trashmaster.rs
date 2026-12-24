use crate::ids::GOBLIN_TRASHMASTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goblin Trashmaster: Other Goblins you control get +1/+1.
// Sacrifice a Goblin: Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_TRASHMASTER,
        "Goblin Trashmaster",
        "{2}{R}{R}",
        &["Goblin", "Warrior"],
        3,
        3,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Goblin")
            .you_control()
            .other(),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Goblin"),
            )],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Sacrifice a Goblin: Destroy target artifact."),
    )
}
