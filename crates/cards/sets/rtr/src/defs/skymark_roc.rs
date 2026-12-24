use crate::ids::SKYMARK_ROC;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Skymark Roc: Flying
// Whenever this creature attacks, you may return target creature defending player controls with toughness 2 or less to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKYMARK_ROC, "Skymark Roc", "{2}{W}{U}", &["Bird"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::creature()
                        .controlled_by(ControllerFilter::DefendingPlayer)
                        .max_toughness(2),
                )],
                Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                },
            )
            .with_text("Whenever this creature attacks, you may return target creature defending player controls with toughness 2 or less to its owner's hand."),
        )
}
