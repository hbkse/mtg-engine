use crate::helpers::*;
use crate::ids::SPECTRAL_DENIAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Spectral Denial: This spell costs {1} less to cast for each creature you control with power 4 or greater.
// Counter target spell unless its controller pays {X}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPECTRAL_DENIAL, "Spectral Denial", "{X}{U}")
        // Rules 601.2f / 118.7a: the reduction may reduce X's generic mana.
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: Some(creatures_you_control().min_power(4)),
            condition: None,
        })
        .spell(
            vec![TargetSpec::spell()],
            // Rule 118.12: {X} is this spell's X.
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::ManaAmount { amount: Amount::X },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        )
}
