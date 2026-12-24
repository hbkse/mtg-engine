use crate::helpers::*;
use crate::ids::VENGEFUL_CREEPER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Vengeful Creeper: Disguise {5}{G} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
// When this creature is turned face up, destroy target artifact or enchantment an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENGEFUL_CREEPER,
        "Vengeful Creeper",
        "{4}{G}",
        &["Plant", "Elemental"],
        5,
        5,
    )
    .with_ability(Ability::disguise("{5}{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![TargetSpec::object(artifact_or_enchantment().opponent_controls())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature is turned face up, destroy target artifact or enchantment an opponent controls."),
    )
}
