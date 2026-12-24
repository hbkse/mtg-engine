use crate::helpers::*;
use crate::ids::CALL_OF_THE_RING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Call of the Ring: At the beginning of your upkeep, the Ring tempts you.
// Whenever you choose a creature as your Ring-bearer, you may pay 2 life. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CALL_OF_THE_RING, "Call of the Ring", "{1}{B}")
        .with_ability(
            Ability::triggered(Trigger::your_upkeep(), vec![], Effect::ring_tempts_you())
                .with_text("At the beginning of your upkeep, the Ring tempts you."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::you_choose_ring_bearer(ObjectFilter::creature()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost(""),
                        life: 2,
                    },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            )
            .with_text("Whenever you choose a creature as your Ring-bearer, you may pay 2 life. If you do, draw a card."),
        )
}
