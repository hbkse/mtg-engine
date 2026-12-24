use crate::ids::CURSE_ARTIFACT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Curse Artifact: Enchant artifact
// At the beginning of the upkeep of enchanted artifact's controller, this Aura deals 2 damage to that player unless they sacrifice that artifact.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CURSE_ARTIFACT,
        "Curse Artifact",
        "{2}{B}{B}",
        ObjectFilter::permanent().with_type(CardType::Artifact),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::StepBegan)
                    .with(EventPredicate::Step(Step::Upkeep))
                    .with(EventPredicate::PlayerIs(PlayerRef::ControllerOfAttached)),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Triggering,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::attached(),
                },
                then: None,
                otherwise: Some(Box::new(Effect::damage(2, PlayerRef::Triggering))),
            },
        )
        .with_text("At the beginning of the upkeep of enchanted artifact's controller, this Aura deals 2 damage to that player unless they sacrifice that artifact."),
    )
}
