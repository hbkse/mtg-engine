use crate::helpers::*;
use crate::ids::SAMI_SHIPS_ENGINEER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Sami, Ship's Engineer: At the beginning of your end step, if you control two or more tapped creatures, create a tapped 2/2 colorless Robot artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAMI_SHIPS_ENGINEER,
        "Sami, Ship's Engineer",
        "{2}{R}{W}",
        &["Human", "Artificer"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            control_at_least(ObjectFilter::creature().tapped(true), 2),
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("eoe", token_ids::ROBOT_2_2_COLORLESS)),
                count: Amount::Fixed(1),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("At the beginning of your end step, if you control two or more tapped creatures, create a tapped 2/2 colorless Robot artifact creature token."),
    )
}
