use crate::helpers::*;
use crate::ids::TWISTED_SEWER_WITCH;
use crate::token_ids::{RAT_1_1_BLACK_THIS_TOKEN_CANT_BLOCK, WICKED};
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Twisted Sewer-Witch: When this creature enters, create a 1/1 black Rat creature token with "This creature can't block." Then for each Rat you control, create a Wicked Role token attached to that Rat. (If you control another Role on it, put that one into the graveyard. Enchanted creature gets +1/+1. When this token is put into a graveyard, each opponent loses 1 life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWISTED_SEWER_WITCH,
        "Twisted Sewer-Witch",
        "{3}{B}{B}",
        &["Human", "Warlock"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("woe", RAT_1_1_BLACK_THIS_TOKEN_CANT_BLOCK), 1),
                // Rule 111.1: one Role per Rat, all created at once.
                create_role(
                    WICKED,
                    Objects::Matching(ObjectFilter::permanent().subtype("Rat").you_control()),
                ),
            ]),
        )
        .with_text("When this creature enters, create a 1/1 black Rat creature token with \"This creature can't block.\" Then for each Rat you control, create a Wicked Role token attached to that Rat."),
    )
}
