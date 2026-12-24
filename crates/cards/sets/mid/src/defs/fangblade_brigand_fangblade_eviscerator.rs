use crate::helpers::*;
use crate::ids::FANGBLADE_BRIGAND_FANGBLADE_EVISCERATOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;

// Fangblade Brigand: {1}{R}: This creature gets +1/+0 and gains first strike until end of turn.
// Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
// // Fangblade Eviscerator: {1}{R}: This creature gets +1/+0 and gains first strike until end of turn.
// {4}{R}: Creatures you control get +2/+0 until end of turn.
// Nightbound (If a player casts at least two spells during their own turn, it becomes day next turn.)
pub fn card() -> CardDefinition {
    let firebreathing = || {
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 0),
                Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
            ]),
        )
        .with_text("{1}{R}: This creature gets +1/+0 and gains first strike until end of turn.")
    };
    CardDefinition::creature(
        FANGBLADE_BRIGAND_FANGBLADE_EVISCERATOR,
        "Fangblade Brigand",
        "{3}{R}",
        &["Human", "Werewolf"],
        3,
        4,
    )
    .with_ability(firebreathing())
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            FANGBLADE_BRIGAND_FANGBLADE_EVISCERATOR,
            "Fangblade Eviscerator",
            "",
            &["Werewolf"],
            4,
            5,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(firebreathing())
        .with_ability(
            Ability::activated(vec![mana("{4}{R}")], vec![], pump_team(2, 0))
                .with_text("{4}{R}: Creatures you control get +2/+0 until end of turn."),
        )
        .with_ability(Ability::nightbound()),
    )
}
