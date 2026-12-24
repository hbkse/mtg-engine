use crate::helpers::*;
use crate::ids::RUNEBOGGLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Runeboggle: Counter target spell unless its controller pays {1}.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RUNEBOGGLE, "Runeboggle", "{2}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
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
            Effect::draw(1),
        ]),
    )
}
