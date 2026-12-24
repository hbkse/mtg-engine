use crate::helpers::*;
use crate::ids::INFESTED_THRINAX;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::state::DelayedAt;

// Infested Thrinax: Flash
// When this creature enters, until end of turn, whenever a nontoken creature you control dies, create a number of 1/1 green Saproling creature tokens equal to that creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INFESTED_THRINAX,
        "Infested Thrinax",
        "{3}{B}{G}",
        &["Lizard"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::when_enters(Effect::delayed(
            DelayedAt::WheneverThisTurn(Box::new(Trigger::dies(
                creatures_you_control().token(false),
            ))),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("m3c", token_ids::SAPROLING),
                // Rule 608.2h: its power as it last existed on the
                // battlefield.
                Amount::at_least_zero(Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                }),
            ),
        ))
        .with_text("When this creature enters, until end of turn, whenever a nontoken creature you control dies, create a number of 1/1 green Saproling creature tokens equal to that creature's power."),
    )
}
