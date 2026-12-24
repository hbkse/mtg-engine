use crate::helpers::{mana, pump_all, token};
use crate::ids::DREY_KEEPER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Drey Keeper: When this creature enters, create two 1/1 green Squirrel creature tokens.
// {3}{B}: Squirrels you control get +1/+0 and gain menace until end of turn. (They can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    let squirrels = || ObjectFilter::permanent().subtype("Squirrel").you_control();
    CardDefinition::creature(
        DREY_KEEPER,
        "Drey Keeper",
        "{3}{B}{G}",
        &["Elf", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("mh2", token_ids::SQUIRREL), 2))
            .with_text("When this creature enters, create two 1/1 green Squirrel creature tokens."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{B}")],
            vec![],
            Effect::seq(vec![
                pump_all(squirrels(), Amount::Fixed(1)),
                Effect::gain_keyword(Objects::Matching(squirrels()), Keyword::Menace),
            ]),
        )
        .with_text("{3}{B}: Squirrels you control get +1/+0 and gain menace until end of turn."),
    )
}
