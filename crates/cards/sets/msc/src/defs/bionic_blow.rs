use crate::helpers::*;
use crate::ids::BIONIC_BLOW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bionic Blow: Target creature you control gets +X/+0 until end of turn. Then it deals damage equal to its power to up to one other target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BIONIC_BLOW, "Bionic Blow", "{X}{R}{R}").spell(
        vec![
            TargetSpec::object(creatures_you_control()),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)).optional(),
        ],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::X,
                toughness: Amount::Fixed(0),
            },
            deals_its(0, 1, Quantity::Power),
        ]),
    )
}
