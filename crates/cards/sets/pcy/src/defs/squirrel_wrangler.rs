use crate::helpers::*;
use crate::ids::SQUIRREL_WRANGLER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Squirrel Wrangler: {1}{G}, Sacrifice a land: Create two 1/1 green Squirrel creature tokens.
// {1}{G}, Sacrifice a land: Squirrel creatures get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    let costs = || {
        vec![
            mana("{1}{G}"),
            Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Land)),
        ]
    };
    CardDefinition::creature(
        SQUIRREL_WRANGLER,
        "Squirrel Wrangler",
        "{2}{G}{G}",
        &["Human", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            costs(),
            vec![],
            Effect::create_tokens(token("pcy", token_ids::SQUIRREL), 2),
        )
        .with_text("{1}{G}, Sacrifice a land: Create two 1/1 green Squirrel creature tokens."),
    )
    .with_ability(
        Ability::activated(
            costs(),
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().subtype("Squirrel")),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("{1}{G}, Sacrifice a land: Squirrel creatures get +1/+1 until end of turn."),
    )
}
