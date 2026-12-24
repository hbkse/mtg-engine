use crate::ids::NOBODY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nobody: When this creature enters, return up to one other target artifact you control to its owner's hand. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(NOBODY, "Nobody", "{1}{U/R}{U/R}", &["Human", "Hero"], 3, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .other(),
                )
                .optional()],
                Effect::seq(vec![
                    Effect::ReturnToHand(Objects::Target(0)),
                    Effect::scry(1),
                ]),
            )
            .with_text("When this creature enters, return up to one other target artifact you control to its owner's hand. Scry 1."),
        )
}
