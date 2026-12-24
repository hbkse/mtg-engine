use crate::ids::NECRITE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Necrite: Whenever this creature attacks and isn't blocked, you may sacrifice it. If you do, destroy target creature defending player controls. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NECRITE, "Necrite", "{1}{B}{B}", &["Thrull"], 2, 2).with_ability(
        // Rule 509.1h: an unblocked attacker; the target is chosen as the
        // trigger goes on the stack (603.3d).
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::attached_self(),
                },
                then: Some(Box::new(Effect::destroy_no_regeneration(Objects::Target(0)))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks and isn't blocked, you may sacrifice it. If you do, destroy target creature defending player controls. It can't be regenerated."),
    )
}
