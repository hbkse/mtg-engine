use crate::helpers::*;
use crate::ids::KIN_TREE_INVOCATION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};

// Kin-Tree Invocation: Create an X/X black and green Spirit Warrior creature token, where X is the greatest toughness among creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KIN_TREE_INVOCATION, "Kin-Tree Invocation", "{B}{G}").spell(
        vec![],
        Effect::sized_tokens(
            token("ktk", token_ids::SPIRIT_WARRIOR),
            Amount::Fixed(1),
            Amount::Aggregate {
                over: Objects::Matching(creatures_you_control()),
                what: Aggregate::GreatestToughness,
            },
        ),
    )
}
