use crate::ids::FLORAL_SPUZZEM;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Floral Spuzzem: Whenever this creature attacks and isn't blocked, you may destroy target artifact defending player controls. If you do, this creature assigns no combat damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLORAL_SPUZZEM,
        "Floral Spuzzem",
        "{3}{G}",
        &["Elemental"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Destroy(Objects::Target(0)),
                    Effect::restrict(Objects::This, Restriction::AssignsNoCombatDamage),
                ])),
            },
        )
        .with_text("Whenever this creature attacks and isn't blocked, you may destroy target artifact defending player controls. If you do, this creature assigns no combat damage this turn."),
    )
}
