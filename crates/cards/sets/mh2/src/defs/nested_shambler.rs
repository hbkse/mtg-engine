use crate::helpers::*;
use crate::ids::NESTED_SHAMBLER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Nested Shambler: When this creature dies, create X tapped 1/1 green Squirrel creature tokens, where X is this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NESTED_SHAMBLER, "Nested Shambler", "{B}", &["Zombie"], 1, 1)
        .with_ability(
            Ability::when_dies(Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("mh2", token_ids::SQUIRREL)),
                // Rule 603.10a: its power as it last existed on the
                // battlefield.
                count: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                },
                tapped: true,
                counters: vec![],
                attached_to: None,
            })
            .with_text("When this creature dies, create X tapped 1/1 green Squirrel creature tokens, where X is this creature's power."),
        )
}
