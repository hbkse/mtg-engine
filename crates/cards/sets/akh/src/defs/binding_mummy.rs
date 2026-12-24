use crate::helpers::*;
use crate::ids::BINDING_MUMMY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Binding Mummy: Whenever another Zombie you control enters, you may tap target artifact or creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BINDING_MUMMY, "Binding Mummy", "{1}{W}", &["Zombie"], 2, 2)
        .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Zombie")
                    .you_control()
                    .other(),
            ),
            vec![TargetSpec::object(artifact_or_creature())],
            Effect::Optional {
                effect: Box::new(Effect::Tap(Objects::Target(0))),
            },
        )
        .with_text(
            "Whenever another Zombie you control enters, you may tap target artifact or creature.",
        ),
    )
}
