use crate::ids::FRANTIC_CONFRONTATION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Frantic Confrontation: Target creature you control gets +X/+0 and gains first strike and trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FRANTIC_CONFRONTATION, "Frantic Confrontation", "{X}{R}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::X,
                toughness: Amount::Fixed(0),
            },
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
        ]),
    )
}
