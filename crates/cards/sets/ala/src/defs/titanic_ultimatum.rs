use crate::helpers::*;
use crate::ids::TITANIC_ULTIMATUM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Titanic Ultimatum: Until end of turn, creatures you control get +5/+5 and gain first strike, trample, and lifelink.
pub fn card() -> CardDefinition {
    let team = || Objects::Matching(creatures_you_control());
    CardDefinition::sorcery(
        TITANIC_ULTIMATUM,
        "Titanic Ultimatum",
        "{R}{R}{G}{G}{G}{W}{W}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            pump_team(5, 5),
            Effect::gain_keyword(team(), Keyword::FirstStrike),
            Effect::gain_keyword(team(), Keyword::Trample),
            Effect::gain_keyword(team(), Keyword::Lifelink),
        ]),
    )
}
