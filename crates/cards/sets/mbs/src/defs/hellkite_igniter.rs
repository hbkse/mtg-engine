use crate::helpers::*;
use crate::ids::HELLKITE_IGNITER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Hellkite Igniter: Flying, haste
// {1}{R}: This creature gets +X/+0 until end of turn, where X is the number of artifacts you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELLKITE_IGNITER,
        "Hellkite Igniter",
        "{5}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: artifacts_you_control(),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{1}{R}: This creature gets +X/+0 until end of turn, where X is the number of artifacts you control."),
    )
}
