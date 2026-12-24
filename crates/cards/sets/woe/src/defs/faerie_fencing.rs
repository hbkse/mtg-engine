use crate::helpers::*;
use crate::ids::FAERIE_FENCING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Faerie Fencing: Target creature gets -X/-X until end of turn. That creature gets an additional -3/-3 until end of turn if you controlled a Faerie as you cast this spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FAERIE_FENCING, "Faerie Fencing", "{X}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Scaled(Box::new(Amount::X), -1),
                toughness: Amount::Scaled(Box::new(Amount::X), -1),
            },
            // Rule 601.2i: judged as the spell was cast.
            Effect::when(
                Condition::WhenCast(Box::new(you_control_one(
                    ObjectFilter::permanent().subtype("Faerie").you_control(),
                ))),
                Effect::pump(0, -3, -3),
            ),
        ]),
    )
}
