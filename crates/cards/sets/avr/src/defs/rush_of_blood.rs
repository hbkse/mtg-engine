use crate::ids::RUSH_OF_BLOOD;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rush of Blood: Target creature gets +X/+0 until end of turn, where X is its power.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RUSH_OF_BLOOD, "Rush of Blood", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::Power,
            },
            toughness: Amount::Fixed(0),
        },
    )
}
