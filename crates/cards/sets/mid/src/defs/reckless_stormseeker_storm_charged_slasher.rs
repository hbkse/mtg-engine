use crate::helpers::*;
use crate::ids::RECKLESS_STORMSEEKER_STORM_CHARGED_SLASHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Reckless Stormseeker: At the beginning of combat on your turn, target creature you control gets +1/+0 and gains haste until end of turn.
// Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
// // Storm-Charged Slasher: At the beginning of combat on your turn, target creature you control gets +2/+0 and gains trample and haste until end of turn.
// Nightbound (If a player casts at least two spells during their own turn, it becomes day next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECKLESS_STORMSEEKER_STORM_CHARGED_SLASHER,
        "Reckless Stormseeker",
        "{2}{R}",
        &["Human", "Werewolf"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::pump(0, 1, 0),
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ]),
        )
        .with_text("At the beginning of combat on your turn, target creature you control gets +1/+0 and gains haste until end of turn."),
    )
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            RECKLESS_STORMSEEKER_STORM_CHARGED_SLASHER,
            "Storm-Charged Slasher",
            "",
            &["Werewolf"],
            3,
            4,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(creatures_you_control())],
                Effect::seq(vec![
                    Effect::pump(0, 2, 0),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                ]),
            )
            .with_text("At the beginning of combat on your turn, target creature you control gets +2/+0 and gains trample and haste until end of turn."),
        )
        .with_ability(Ability::nightbound()),
    )
}
