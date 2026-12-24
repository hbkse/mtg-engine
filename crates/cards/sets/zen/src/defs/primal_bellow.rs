use crate::helpers::*;
use crate::ids::PRIMAL_BELLOW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Primal Bellow: Target creature gets +1/+1 until end of turn for each Forest you control.
pub fn card() -> CardDefinition {
    let forests = || count(ObjectFilter::permanent().subtype("Forest").you_control());
    CardDefinition::instant(PRIMAL_BELLOW, "Primal Bellow", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: forests(),
            toughness: forests(),
        },
    )
}
