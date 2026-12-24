use crate::ids::PURIFYING_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Purifying Dragon: Flying
// Whenever this creature attacks, it deals 1 damage to target creature defending player controls. If that creature is a Zombie, this creature deals 2 damage to it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PURIFYING_DRAGON,
        "Purifying Dragon",
        "{3}{R}{R}",
        &["Dragon"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::if_else(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().subtype("Zombie"),
                },
                Effect::damage(2, 0),
                Effect::damage(1, 0),
            ),
        )
        .with_text("Whenever this creature attacks, it deals 1 damage to target creature defending player controls. If that creature is a Zombie, this creature deals 2 damage to it instead."),
    )
}
