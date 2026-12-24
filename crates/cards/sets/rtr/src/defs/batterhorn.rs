use crate::ids::BATTERHORN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Batterhorn: When this creature enters, you may destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BATTERHORN, "Batterhorn", "{4}{R}", &["Beast"], 4, 3).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Optional {
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may destroy target artifact."),
    )
}
