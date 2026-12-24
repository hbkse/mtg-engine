use crate::ids::MANGLEHORN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Manglehorn: When this creature enters, you may destroy target artifact.
// Artifacts your opponents control enter tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MANGLEHORN, "Manglehorn", "{2}{G}", &["Beast"], 2, 2)
        .with_ability(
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
        .with_ability(Ability::Static(StaticAbility::EntersTapped {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .opponent_controls(),
        }))
}
