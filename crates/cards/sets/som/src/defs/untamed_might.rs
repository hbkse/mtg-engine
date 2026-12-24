use crate::ids::UNTAMED_MIGHT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Untamed Might: Target creature gets +X/+X until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNTAMED_MIGHT, "Untamed Might", "{X}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: Amount::X,
            toughness: Amount::X,
        },
    )
}
