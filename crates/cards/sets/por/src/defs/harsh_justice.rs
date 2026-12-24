use crate::helpers::*;
use crate::ids::HARSH_JUSTICE;
use mtg_engine_core::ability::{DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Harsh Justice: Cast this spell only during the declare attackers step and only if you've been attacked this step.
// This turn, whenever an attacking creature deals combat damage to you, it deals that much damage to its controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HARSH_JUSTICE, "Harsh Justice", "{2}{W}")
        .with_ability(cast_only_if_attacked_this_step())
        .spell(
            vec![],
            // Rule 603.7b: a delayed triggered ability lasting this turn.
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::deals_damage(
                    ObjectFilter::creature().attacking(),
                    Some(true),
                    DamageRecipient::Player(Who::You),
                ))),
                Effect::DealDamage {
                    from: Objects::Triggering,
                    to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                    amount: Amount::EventAmount,
                },
            )
            .this_turn(),
        )
}
