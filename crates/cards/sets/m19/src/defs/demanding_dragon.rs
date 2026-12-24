use crate::ids::DEMANDING_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Demanding Dragon: Flying
// When this creature enters, it deals 5 damage to target opponent unless that player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEMANDING_DRAGON,
        "Demanding Dragon",
        "{3}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::PayOrElse {
                payer: PlayerRef::Target(0),
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::creature(),
                },
                then: None,
                otherwise: Some(Box::new(Effect::damage(5, 0))),
            },
        )
        .with_text("When this creature enters, it deals 5 damage to target opponent unless that player sacrifices a creature of their choice."),
    )
}
