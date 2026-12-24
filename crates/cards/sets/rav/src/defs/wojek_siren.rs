use crate::helpers::*;
use crate::ids::WOJEK_SIREN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wojek Siren: Radiance — Target creature and each other creature that shares a color with it get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WOJEK_SIREN, "Wojek Siren", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Matching(radiance(ObjectFilter::creature())),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    )
}
