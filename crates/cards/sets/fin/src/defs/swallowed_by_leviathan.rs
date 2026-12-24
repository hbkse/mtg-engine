use crate::helpers::*;
use crate::ids::SWALLOWED_BY_LEVIATHAN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Swallowed by Leviathan: Choose target spell. Surveil 2, then counter the chosen spell unless its controller pays {1} for each card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SWALLOWED_BY_LEVIATHAN, "Swallowed by Leviathan", "{2}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::surveil(2),
            // Rule 118.12: "unless its controller pays".
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::ManaAmount {
                    amount: count(ObjectFilter::card_in_graveyard().you_own()),
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        ]),
    )
}
