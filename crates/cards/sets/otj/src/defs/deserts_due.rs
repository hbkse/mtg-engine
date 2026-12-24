use crate::helpers::*;
use crate::ids::DESERTS_DUE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Desert's Due: Target creature gets -2/-2 until end of turn. It gets an additional -1/-1 until end of turn for each Desert you control.
pub fn card() -> CardDefinition {
    // -2 and one more for each Desert, counted as it resolves.
    let shrink = || {
        Amount::Minus(
            Box::new(Amount::Fixed(-2)),
            Box::new(count(
                ObjectFilter::permanent().subtype("Desert").you_control(),
            )),
        )
    };
    CardDefinition::instant(DESERTS_DUE, "Desert's Due", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: shrink(),
            toughness: shrink(),
        },
    )
}
