use crate::helpers::*;
use crate::ids::GOBLIN_VANDAL;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Goblin Vandal: Whenever this creature attacks and isn't blocked, you may pay {R}. If you do, destroy target artifact defending player controls and this creature assigns no combat damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_VANDAL,
        "Goblin Vandal",
        "{R}",
        &["Goblin", "Rogue"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{R}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::Destroy(Objects::Target(0)),
                    Effect::restrict(Objects::This, Restriction::AssignsNoCombatDamage),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks and isn't blocked, you may pay {R}. If you do, destroy target artifact defending player controls and this creature assigns no combat damage this turn."),
    )
}
