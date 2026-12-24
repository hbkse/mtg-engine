use crate::helpers::*;
use crate::ids::TSAGAN_RAIDER_WARLORD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Tsagan, Raider Warlord: Double strike
// Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// Whenever Tsagan attacks, creatures you control get +1/+0 until end of turn for each creature you control with first strike or double strike.
// Max speed — Tsagan has deathtouch and other creatures you control have first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TSAGAN_RAIDER_WARLORD,
        "Tsagan, Raider Warlord",
        "{R}{W}{B}",
        &["Dinosaur", "Berserker"],
        1,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(Ability::start_your_engines())
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            pump_all(
                creatures_you_control(),
                // One with both counts once.
                count(creatures_you_control().any_of(vec![
                    ObjectFilter::creature().with_keyword(Keyword::FirstStrike),
                    ObjectFilter::creature().with_keyword(Keyword::DoubleStrike),
                ])),
            ),
        )
        .with_text("Whenever Tsagan attacks, creatures you control get +1/+0 until end of turn for each creature you control with first strike or double strike."),
    )
    .with_ability(Ability::max_speed(Ability::Keyword(Keyword::Deathtouch)))
    .with_ability(Ability::max_speed(Ability::grant(
        creatures_you_control().other(),
        Keyword::FirstStrike,
    )))
}
