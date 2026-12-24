use crate::helpers::*;
use crate::ids::PAINFUL_QUANDARY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Painful Quandary: Whenever an opponent casts a spell, that player loses 5 life unless they discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PAINFUL_QUANDARY, "Painful Quandary", "{3}{B}{B}")
        .with_ability(Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Triggering,
                cost: ResolutionCost::Discard { count: 1 },
                then: None,
                otherwise: Some(Box::new(lose(5, PlayerRef::Triggering))),
            },
        ).with_text("Whenever an opponent casts a spell, that player loses 5 life unless they discard a card."))
}
