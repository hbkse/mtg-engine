use crate::helpers::*;
use crate::ids::THE_UNBEATABLE_SQUIRREL_GIRL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// The Unbeatable Squirrel Girl: Do You Like Squirrels? — Whenever The Unbeatable Squirrel Girl enters or attacks, create a 1/1 green Squirrel creature token.
// I LOVE Squirrels! — {1}{G}{G}{G}: Create X 1/1 green Squirrel creature tokens, where X is the number of Squirrels you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_UNBEATABLE_SQUIRREL_GIRL,
        "The Unbeatable Squirrel Girl",
        "{1}{G}{G}{G}",
        &["Squirrel", "Human", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::create_tokens(token("msh", token_ids::SQUIRREL), 1),
        )
        .with_text("Do You Like Squirrels? — Whenever The Unbeatable Squirrel Girl enters or attacks, create a 1/1 green Squirrel creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}{G}{G}")],
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("msh", token_ids::SQUIRREL)),
                count: count(ObjectFilter::permanent().subtype("Squirrel").you_control()),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("I LOVE Squirrels! — {1}{G}{G}{G}: Create X 1/1 green Squirrel creature tokens, where X is the number of Squirrels you control."),
    )
}
