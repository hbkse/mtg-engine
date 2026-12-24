use crate::helpers::*;
use crate::ids::FRIGHTFUL_DELUSION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Frightful Delusion: Counter target spell unless its controller pays {1}. That player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FRIGHTFUL_DELUSION, "Frightful Delusion", "{2}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
            // Whether or not it was countered.
            discard_for(1, PlayerRef::ControllerOfTarget(0)),
        ]),
    )
}
