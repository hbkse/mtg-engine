use crate::helpers::*;
use crate::ids::BOROS_GUILDMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Boros Guildmage: {1}{R}: Target creature gains haste until end of turn.
// {1}{W}: Target creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOROS_GUILDMAGE,
        "Boros Guildmage",
        "{R/W}{R/W}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        )
        .with_text("{1}{R}: Target creature gains haste until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        )
        .with_text("{1}{W}: Target creature gains first strike until end of turn."),
    )
}
