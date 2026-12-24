use crate::helpers::*;
use crate::ids::RAKSHASAS_DISDAIN;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rakshasa's Disdain: Counter target spell unless its controller pays {1} for each card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAKSHASAS_DISDAIN, "Rakshasa's Disdain", "{2}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::ManaAmount {
                amount: count(ObjectFilter::card_in_graveyard().you_own()),
            },
            then: None,
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    )
}
