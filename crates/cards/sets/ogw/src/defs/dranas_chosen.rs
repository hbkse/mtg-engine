use crate::helpers::*;
use crate::ids::DRANAS_CHOSEN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Drana's Chosen: Cohort — {T}, Tap an untapped Ally you control: Create a tapped 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRANAS_CHOSEN,
        "Drana's Chosen",
        "{3}{B}",
        &["Vampire", "Shaman", "Ally"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::tap_matching(ObjectFilter::permanent()
                        .subtype("Ally")
                        .you_control()
                        .tapped(false)
                        .other(), 1),
            ],
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("ogw", token_ids::ZOMBIE_2_2_BLACK)),
                count: Amount::Fixed(1),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("Cohort — {T}, Tap an untapped Ally you control: Create a tapped 2/2 black Zombie creature token."),
    )
}
