use crate::helpers::*;
use crate::ids::RUST_SCARAB;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Rust Scarab: Whenever this creature becomes blocked, you may destroy target artifact or enchantment defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUST_SCARAB, "Rust Scarab", "{4}{G}", &["Insect"], 4, 5).with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![TargetSpec::object(
                artifact_or_enchantment().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::Optional {
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            },
        )
        .with_text("Whenever this creature becomes blocked, you may destroy target artifact or enchantment defending player controls."),
    )
}
