use crate::helpers::*;
use crate::ids::TAKE_OUT_THE_TRASH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Take Out the Trash: Take Out the Trash deals 3 damage to target creature or planeswalker. If you control a Raccoon, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TAKE_OUT_THE_TRASH, "Take Out the Trash", "{1}{R}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::seq(vec![
            Effect::damage(3, 0),
            Effect::when(
                you_control_one(ObjectFilter::permanent().subtype("Raccoon").you_control()),
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Discard { count: 1 },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            ),
        ]),
    )
}
