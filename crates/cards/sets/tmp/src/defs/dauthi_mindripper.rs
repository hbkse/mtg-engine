use crate::helpers::*;
use crate::ids::DAUTHI_MINDRIPPER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Dauthi Mindripper: Shadow (This creature can block or be blocked by only creatures with shadow.)
// Whenever this creature attacks and isn't blocked, you may sacrifice it. If you do, defending player discards three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAUTHI_MINDRIPPER,
        "Dauthi Mindripper",
        "{3}{B}",
        &["Dauthi", "Minion"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Shadow])
    .with_ability(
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
