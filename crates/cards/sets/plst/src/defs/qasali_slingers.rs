use crate::helpers::*;
use crate::ids::QASALI_SLINGERS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Qasali Slingers: Reach
// Whenever this creature or another Cat you control enters, you may destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(QASALI_SLINGERS, "Qasali Slingers", "{4}{G}", &["Cat", "Warrior"], 3, 5)
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    of_type("Cat").you_control(),
                ])),
                vec![TargetSpec::object(artifact_or_enchantment())],
                Effect::Optional {
                    effect: Box::new(Effect::Destroy(Objects::Target(0))),
                },
            )
            .with_text("Whenever this creature or another Cat you control enters, you may destroy target artifact or enchantment."),
        )
}
