use crate::helpers::*;
use crate::ids::SOUL_READ;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Soul Read: Choose one —
// • Counter target spell unless its controller pays {4}.
// • Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SOUL_READ, "Soul Read", "{3}{U}").modal(vec![
        (
            vec![TargetSpec::spell()],
            // Rule 118.12: "unless its controller pays".
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{4}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        ),
        (vec![], Effect::draw(2)),
    ])
}
