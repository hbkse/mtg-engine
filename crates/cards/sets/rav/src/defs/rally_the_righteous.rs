use crate::helpers::*;
use crate::ids::RALLY_THE_RIGHTEOUS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rally the Righteous: Radiance — Untap target creature and each other creature that shares a color with it. Those creatures get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RALLY_THE_RIGHTEOUS, "Rally the Righteous", "{1}{R}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Untap(Objects::Matching(radiance(ObjectFilter::creature()))),
            Effect::Pump {
                what: Objects::Matching(radiance(ObjectFilter::creature())),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        ]),
    )
}
