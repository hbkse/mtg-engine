use crate::helpers::*;
use crate::ids::CONFUSTICATE_AND_BEBOTHER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Confusticate and Bebother: Choose one —
// • Counter target spell unless its controller pays {4}.
// • Draw two cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        CONFUSTICATE_AND_BEBOTHER,
        "Confusticate and Bebother",
        "{2}{U}",
    )
    .modal(vec![
        (
            vec![TargetSpec::spell()],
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
        (vec![], Effect::seq(vec![Effect::draw(2), discard(1)])),
    ])
}
