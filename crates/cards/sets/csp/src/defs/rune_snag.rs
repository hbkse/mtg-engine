use crate::helpers::*;
use crate::ids::RUNE_SNAG;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rune Snag: Counter target spell unless its controller pays {2} plus an additional {2} for each card named Rune Snag in each graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RUNE_SNAG, "Rune Snag", "{1}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::ManaAmount {
                amount: Amount::Plus(
                    Box::new(Amount::Scaled(
                        Box::new(count(ObjectFilter::card_in_graveyard().named("Rune Snag"))),
                        2,
                    )),
                    2,
                ),
            },
            then: None,
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    )
}
