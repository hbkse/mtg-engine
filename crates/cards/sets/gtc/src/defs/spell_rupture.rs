use crate::helpers::*;
use crate::ids::SPELL_RUPTURE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Spell Rupture: Counter target spell unless its controller pays {X}, where X is the greatest power among creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPELL_RUPTURE, "Spell Rupture", "{1}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::PayOrElse {
            payer: PlayerRef::ControllerOfTarget(0),
            cost: ResolutionCost::ManaAmount {
                amount: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control()),
                    what: Aggregate::GreatestPower,
                },
            },
            then: None,
            otherwise: Some(Box::new(Effect::counter(0))),
        },
    )
}
