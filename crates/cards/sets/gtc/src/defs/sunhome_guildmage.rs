use crate::helpers::*;
use crate::ids::SUNHOME_GUILDMAGE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sunhome Guildmage: {1}{R}{W}: Creatures you control get +1/+0 until end of turn.
// {2}{R}{W}: Create a 1/1 red and white Soldier creature token with haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNHOME_GUILDMAGE,
        "Sunhome Guildmage",
        "{R}{W}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{1}{R}{W}")], vec![], pump_team(1, 0))
            .with_text("{1}{R}{W}: Creatures you control get +1/+0 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}{W}")],
            vec![],
            Effect::create_tokens(
                token("gtc", token_ids::SOLDIER_1_1_WHITE_RED).with_keywords(&[Keyword::Haste]),
                1,
            ),
        )
        .with_text("{2}{R}{W}: Create a 1/1 red and white Soldier creature token with haste."),
    )
}
