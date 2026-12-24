use crate::helpers::*;
use crate::ids::INFINITE_GUIDELINE_STATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Infinite Guideline Station: When Infinite Guideline Station enters, create a tapped 2/2 colorless Robot artifact creature token for each multicolored permanent you control.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 12+.)
// 12+ | Flying
// Whenever Infinite Guideline Station attacks, draw a card for each multicolored permanent you control.
pub fn card() -> CardDefinition {
    let multicolored = || count(ObjectFilter::permanent().you_control().multicolored());
    CardDefinition::artifact(
        INFINITE_GUIDELINE_STATION,
        "Infinite Guideline Station",
        "{W}{U}{B}{R}{G}",
    )
    .legendary()
    .with_subtypes(&["Spacecraft"])
    .with_pt(7, 15)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("eoe", token_ids::ROBOT_2_2_COLORLESS)),
                count: multicolored(),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("When Infinite Guideline Station enters, create a tapped 2/2 colorless Robot artifact creature token for each multicolored permanent you control."),
    )
    .with_ability(Ability::station())
    .station_symbol(
        12,
        vec![
            Ability::Keyword(Keyword::Flying),
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: multicolored(),
                },
            )
            .with_text("Whenever Infinite Guideline Station attacks, draw a card for each multicolored permanent you control."),
        ],
        true,
    )
}
