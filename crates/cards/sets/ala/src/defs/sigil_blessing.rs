use crate::helpers::*;
use crate::ids::SIGIL_BLESSING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{Predicate, TargetSpec};

// Sigil Blessing: Until end of turn, target creature you control gets +3/+3 and other creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SIGIL_BLESSING, "Sigil Blessing", "{G}{W}").spell(
        vec![TargetSpec::object(creatures_you_control())],
        Effect::seq(vec![
            Effect::pump(0, 3, 3),
            // Only creatures you control as this resolves (611.2c).
            Effect::Pump {
                what: Objects::Matching(
                    creatures_you_control().with(Predicate::Not(Box::new(Predicate::IsTarget(0)))),
                ),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ]),
    )
}
