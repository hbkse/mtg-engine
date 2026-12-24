use crate::ids::PEDAL_TO_THE_METAL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Pedal to the Metal: Target creature gets +X/+0 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PEDAL_TO_THE_METAL, "Pedal to the Metal", "{X}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::X,
                toughness: Amount::Fixed(0),
            },
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        ]),
    )
}
