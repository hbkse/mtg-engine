use crate::helpers::*;
use crate::ids::MINDSTAB_THRULL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Mindstab Thrull: Whenever this creature attacks and isn't blocked, you may sacrifice it. If you do, defending player discards three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINDSTAB_THRULL,
        "Mindstab Thrull",
        "{1}{B}{B}",
        &["Thrull"],
        2,
        2,
    )
    .with_ability(
        // Rule 509.1h: an unblocked attacker; 508.5: the defending player
        // it attacked, after it's gone.
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::attached_self(),
                },
                then: Some(Box::new(discard_for(3, PlayerRef::DefendingPlayer))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks and isn't blocked, you may sacrifice it. If you do, defending player discards three cards."),
    )
}
