use crate::helpers::*;
use crate::ids::BOUNDARY_LANDS_RANGER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Boundary Lands Ranger: At the beginning of combat on your turn, if you control a creature with power 4 or greater, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOUNDARY_LANDS_RANGER,
        "Boundary Lands Ranger",
        "{1}{R}",
        &["Human", "Ranger"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            you_control_one(ObjectFilter::creature().you_control().min_power(4)),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of combat on your turn, if you control a creature with power 4 or greater, you may discard a card. If you do, draw a card."),
    )
}
