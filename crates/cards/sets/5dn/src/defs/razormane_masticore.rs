use crate::ids::RAZORMANE_MASTICORE;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Razormane Masticore: First strike (This creature deals combat damage before creatures without first strike.)
// At the beginning of your upkeep, sacrifice this creature unless you discard a card.
// At the beginning of your draw step, you may have this creature deal 3 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAZORMANE_MASTICORE,
        "Razormane Masticore",
        "{5}",
        &["Masticore"],
        5,
        5,
    )
    .also_type(Artifact)
    .with_keywords(&[FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text("At the beginning of your upkeep, sacrifice this creature unless you discard a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Draw, Who::You),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::damage(3, 0)),
            },
        )
        .with_text("At the beginning of your draw step, you may have this creature deal 3 damage to target creature."),
    )
}
