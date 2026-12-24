use crate::helpers::*;
use crate::ids::STYMIED_HOPES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Stymied Hopes: Counter target spell unless its controller pays {1}. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STYMIED_HOPES, "Stymied Hopes", "{1}{U}").spell(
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
            Effect::scry(1),
        ]),
    )
}
