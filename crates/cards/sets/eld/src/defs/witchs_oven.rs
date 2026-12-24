use crate::helpers::*;
use crate::ids::WITCHS_OVEN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Witch's Oven: {T}, Sacrifice a creature: Create a Food token. If the sacrificed creature's toughness was 4 or greater, create two Food tokens instead.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WITCHS_OVEN, "Witch's Oven", "{1}").with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::creature().you_control()),
            ],
            vec![],
            Effect::if_else(
                Condition::Matches {
                    what: Objects::PaidForCost,
                    filter: ObjectFilter::in_zone(FilterZone::Any).min_toughness(4),
                },
                Effect::create_tokens(token("eld", token_ids::FOOD), 2),
                Effect::create_tokens(token("eld", token_ids::FOOD), 1),
            ),
        )
        .with_text("{T}, Sacrifice a creature: Create a Food token. If the sacrificed creature's toughness was 4 or greater, create two Food tokens instead."),
    )
}
