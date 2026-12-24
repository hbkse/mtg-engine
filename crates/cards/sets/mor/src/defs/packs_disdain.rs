use crate::helpers::*;
use crate::ids::PACKS_DISDAIN;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pack's Disdain: Choose a creature type. Target creature gets -1/-1 until end of turn for each permanent of the chosen type you control.
pub fn card() -> CardDefinition {
    let permanents = || {
        Amount::Scaled(
            Box::new(count(ObjectFilter::permanent().chosen_type().you_control())),
            -1,
        )
    };
    CardDefinition::instant(PACKS_DISDAIN, "Pack's Disdain", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            // Rule 608.2d: chosen as it resolves.
            Effect::ChooseCreatureType,
            Effect::Pump {
                what: Objects::Target(0),
                power: permanents(),
                toughness: permanents(),
            },
        ]),
    )
}
