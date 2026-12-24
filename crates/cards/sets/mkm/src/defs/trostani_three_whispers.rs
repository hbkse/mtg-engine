use crate::helpers::*;
use crate::ids::TROSTANI_THREE_WHISPERS;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Trostani, Three Whispers: {1}{G}: Target creature gains deathtouch until end of turn.
// {G/W}: Target creature gains vigilance until end of turn.
// {2}{W}: Target creature gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TROSTANI_THREE_WHISPERS,
        "Trostani, Three Whispers",
        "{G}{G/W}{W}",
        &["Dryad"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{1}{G}"))],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Deathtouch),
        )
        .with_text("{1}{G}: Target creature gains deathtouch until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{G/W}"))],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Vigilance),
        )
        .with_text("{G/W}: Target creature gains vigilance until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{2}{W}"))],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), DoubleStrike),
        )
        .with_text("{2}{W}: Target creature gains double strike until end of turn."),
    )
}
