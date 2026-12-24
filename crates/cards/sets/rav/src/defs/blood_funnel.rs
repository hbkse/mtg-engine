use crate::ids::BLOOD_FUNNEL;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

use crate::helpers::*;

// Blood Funnel: Noncreature spells you cast cost {2} less to cast.
// Whenever you cast a noncreature spell, counter that spell unless you sacrifice a creature.
pub fn card() -> CardDefinition {
    let noncreature = || ObjectFilter::spell().not_type(CardType::Creature);
    CardDefinition::enchantment(BLOOD_FUNNEL, "Blood Funnel", "{1}{B}")
        .with_ability(Ability::Static(StaticAbility::cost_reduction_mana(
            noncreature().you_control(),
            "{2}",
        )))
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, noncreature()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: creatures_you_control(),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::counter(Objects::Triggering))),
                },
            )
            .with_text("Whenever you cast a noncreature spell, counter that spell unless you sacrifice a creature."),
        )
}
