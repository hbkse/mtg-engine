use crate::helpers::*;
use crate::ids::RHYSTIC_SYPHON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Rhystic Syphon: Unless target player pays {3}, that player loses 5 life and you gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RHYSTIC_SYPHON, "Rhystic Syphon", "{3}{B}{B}").spell(
        vec![TargetSpec::player()],
        // Rule 118.12a.
        Effect::PayOrElse {
            payer: PlayerRef::Target(0),
            cost: ResolutionCost::Mana {
                mana: cost("{3}"),
                life: 0,
            },
            then: None,
            otherwise: Some(Box::new(Effect::seq(vec![
                lose(5, PlayerRef::Target(0)),
                Effect::gain_life(5),
            ]))),
        },
    )
}
