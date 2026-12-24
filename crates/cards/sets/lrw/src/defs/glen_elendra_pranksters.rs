use crate::helpers::*;
use crate::ids::GLEN_ELENDRA_PRANKSTERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Glen Elendra Pranksters: Flying
// Whenever you cast a spell during an opponent's turn, you may return target creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLEN_ELENDRA_PRANKSTERS,
        "Glen Elendra Pranksters",
        "{3}{U}",
        &["Faerie", "Wizard"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::you_cast(ObjectFilter::spell()),
            Condition::Not(Box::new(Condition::YourTurn)),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("Whenever you cast a spell during an opponent's turn, you may return target creature you control to its owner's hand."),
    )
}
