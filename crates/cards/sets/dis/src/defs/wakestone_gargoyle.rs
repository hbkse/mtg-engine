use crate::helpers::*;
use crate::ids::WAKESTONE_GARGOYLE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wakestone Gargoyle: Defender, flying
// {1}{W}: Creatures you control with defender can attack this turn as though they didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAKESTONE_GARGOYLE,
        "Wakestone Gargoyle",
        "{3}{W}",
        &["Gargoyle"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![],
            // Rule 611.2c: a rules change, so it covers creatures that arrive later.
            Effect::grant_player_abilities(vec![Ability::Static(
                StaticAbility::AttackAsThoughNoDefender {
                    filter: creatures_you_control().with_keyword(Keyword::Defender),
                },
            )]),
        )
        .with_text("{1}{W}: Creatures you control with defender can attack this turn as though they didn't have defender."),
    )
}
