use crate::ids::THRILLING_DISCOVERY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Thrilling Discovery: You gain 2 life. Then you may discard two cards. If you do, draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THRILLING_DISCOVERY, "Thrilling Discovery", "{R}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::gain_life(2),
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 2 },
                then: Some(Box::new(Effect::draw(3))),
                otherwise: None,
            },
        ]),
    )
}
