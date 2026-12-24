use crate::ids::WHIRLING_STRIKE;
use mtg_engine_core::ability::Keyword::{FirstStrike, Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Whirling Strike: Target creature gets +2/+0 and gains first strike and trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WHIRLING_STRIKE, "Whirling Strike", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Target(0),
                power: 2.into(),
                toughness: 0.into(),
            },
            Effect::gain_keyword(Objects::Target(0), FirstStrike),
            Effect::gain_keyword(Objects::Target(0), Trample),
        ]),
    )
}
