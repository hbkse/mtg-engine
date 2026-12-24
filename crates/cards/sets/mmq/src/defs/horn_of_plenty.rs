use crate::helpers::*;
use crate::ids::HORN_OF_PLENTY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Horn of Plenty: Whenever a player casts a spell, they may pay {1}. If the player does, they draw a card at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HORN_OF_PLENTY, "Horn of Plenty", "{6}").with_ability(
    Ability::triggered(Trigger::casts(Who::Any, ObjectFilter::spell()), vec![], Effect::PayOrElse {
        payer: PlayerRef::Triggering,
        cost: ResolutionCost::Mana { mana: cost("{1}"), life: 0 },
        then: Some(Box::new(at_next_end_step(Effect::DrawCards { player: PlayerRef::Triggering, count: Amount::Fixed(1) }))),
        otherwise: None,
    }).with_text("Whenever a player casts a spell, they may pay {1}. If the player does, they draw a card at the beginning of the next end step."))
}
