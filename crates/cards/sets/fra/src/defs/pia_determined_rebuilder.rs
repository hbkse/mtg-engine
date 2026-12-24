use crate::helpers::*;
use crate::ids::PIA_DETERMINED_REBUILDER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Pia, Determined Rebuilder: When Pia enters, create a 1/1 colorless Thopter artifact creature token with flying. {5}{R}: Target creature gets +X/+0 until end of turn, where X is the number of artifacts you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIA_DETERMINED_REBUILDER,
        "Pia, Determined Rebuilder",
        "{2}{R}",
        &["Human", "Artificer"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("fra", token_ids::THOPTER_1_1_COLORLESS), 1)).with_text(
            "When Pia enters, create a 1/1 colorless Thopter artifact creature token with flying.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{5}{R}")],
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: artifacts_you_control(),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{5}{R}: Target creature gets +X/+0 until end of turn, where X is the number of artifacts you control."),
    )
}
