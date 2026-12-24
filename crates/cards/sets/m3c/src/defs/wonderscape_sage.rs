use crate::helpers::*;
use crate::ids::WONDERSCAPE_SAGE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::subtypes::{BASIC_LAND_TYPES, LAND_TYPES};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Wonderscape Sage: Flying
// {T}, Return a land you control to its owner's hand: Draw a card. Then discard a card unless that land had a nonbasic land type.
pub fn card() -> CardDefinition {
    // Rules 205.3i / 305.6: the land types but the five basic ones.
    let nonbasic_types: Vec<String> = LAND_TYPES
        .iter()
        .filter(|t| !BASIC_LAND_TYPES.iter().any(|(basic, _)| basic == *t))
        .map(|t| t.to_string())
        .collect();
    CardDefinition::creature(
        WONDERSCAPE_SAGE,
        "Wonderscape Sage",
        "{1}{U}",
        &["Moonfolk", "Wizard"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::return_permanent(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ],
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                // Rule 608.2h: the land as it last existed on the battlefield.
                Effect::when(
                    Condition::Not(Box::new(Condition::Matches {
                        what: Objects::PermanentsPaidForCost,
                        filter: ObjectFilter::permanent()
                            .with(Predicate::Subtype(nonbasic_types)),
                    })),
                    discard(1),
                ),
            ]),
        )
        .with_text("{T}, Return a land you control to its owner's hand: Draw a card. Then discard a card unless that land had a nonbasic land type."),
    )
}
