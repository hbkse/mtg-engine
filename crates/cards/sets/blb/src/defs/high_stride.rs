use crate::ids::HIGH_STRIDE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// High Stride: Target creature gets +1/+3 and gains reach until end of turn. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HIGH_STRIDE, "High Stride", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(3),
            },
            Effect::gain_keyword(Objects::Target(0), Keyword::Reach),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
