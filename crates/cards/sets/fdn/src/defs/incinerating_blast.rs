use crate::ids::INCINERATING_BLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Incinerating Blast: Incinerating Blast deals 6 damage to target creature. You may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INCINERATING_BLAST, "Incinerating Blast", "{4}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(6, 0),
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        ]),
    )
}
