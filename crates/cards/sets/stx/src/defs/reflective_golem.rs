use crate::helpers::*;
use crate::ids::REFLECTIVE_GOLEM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Reflective Golem: Whenever you cast an instant or sorcery spell that targets only this creature, you may pay {2}. If you do, copy that spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(REFLECTIVE_GOLEM, "Reflective Golem", "{3}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Golem"])
        .with_pt(2, 3)
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::You,
                    instant_or_sorcery_spell().targets_only(ObjectFilter::attached_self()),
                ),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{2}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::copy_spell(Objects::Triggering))),
                    otherwise: None,
                },
            )
            .with_text("Whenever you cast an instant or sorcery spell that targets only this creature, you may pay {2}. If you do, copy that spell. You may choose new targets for the copy."),
        )
}
