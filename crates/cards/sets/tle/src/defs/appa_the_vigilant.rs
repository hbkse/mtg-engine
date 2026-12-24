use crate::helpers::*;
use crate::ids::APPA_THE_VIGILANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Appa, the Vigilant: Flying, vigilance
// Whenever Appa or another Ally you control enters, creatures you control get +1/+1 and gain flying and vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APPA_THE_VIGILANT,
        "Appa, the Vigilant",
        "{5}{W}{W}",
        &["Bison", "Ally"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            Effect::seq(vec![
                pump_team(1, 1),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Flying),
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::Vigilance,
                ),
            ]),
        )
        .with_text("Whenever Appa or another Ally you control enters, creatures you control get +1/+1 and gain flying and vigilance until end of turn."),
    )
}
