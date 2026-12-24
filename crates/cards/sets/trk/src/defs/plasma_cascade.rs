use crate::ids::PLASMA_CASCADE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Plasma Cascade: Plasma Cascade deals 3 damage to any target. You may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PLASMA_CASCADE, "Plasma Cascade", "{2}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(3, 0),
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        ]),
    )
}
