use crate::helpers::*;
use crate::ids::HUNTERS_INSIGHT;
use mtg_engine_core::ability::{DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Hunter's Insight: Choose target creature you control. Whenever that creature deals combat damage to a player or planeswalker this turn, draw that many cards.
pub fn card() -> CardDefinition {
    // Rule 603.7c: "that creature" (the target) is fixed in the delayed
    // trigger's event as it's created.
    let that_creature = || ObjectFilter::permanent().with(Predicate::IsTarget(0));
    CardDefinition::instant(HUNTERS_INSIGHT, "Hunter's Insight", "{2}{G}").spell(
        vec![TargetSpec::object(creatures_you_control())],
        Effect::delayed(
            DelayedAt::WheneverThisTurn(Box::new(Trigger::AnyOf(vec![
                Trigger::deals_damage(
                    that_creature(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                Trigger::On(
                    EventFilter::new(EventKind::DamageDealt)
                        .source(that_creature())
                        .with(EventPredicate::Combat(true))
                        .object(ObjectFilter::permanent().with_type(CardType::Planeswalker)),
                ),
            ]))),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::EventAmount,
            },
        ),
    )
}
