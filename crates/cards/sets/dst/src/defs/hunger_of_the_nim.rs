use crate::helpers::*;
use crate::ids::HUNGER_OF_THE_NIM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Hunger of the Nim: Target creature gets +1/+0 until end of turn for each artifact you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HUNGER_OF_THE_NIM, "Hunger of the Nim", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: artifacts_you_control(),
            toughness: Amount::Fixed(0),
        },
    )
}
