use crate::helpers::*;
use crate::ids::DEFILE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Defile: Target creature gets -1/-1 until end of turn for each Swamp you control.
pub fn card() -> CardDefinition {
    let minus_swamps = || {
        Amount::Scaled(
            Box::new(count(
                ObjectFilter::permanent().subtype("Swamp").you_control(),
            )),
            -1,
        )
    };
    CardDefinition::instant(DEFILE, "Defile", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: minus_swamps(),
            toughness: minus_swamps(),
        },
    )
}
