use crate::helpers::*;
use crate::ids::FROM_BEYOND;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// From Beyond: Devoid (This card has no color.)
// At the beginning of your upkeep, create a 1/1 colorless Eldrazi Scion creature token. It has "Sacrifice this token: Add {C}."
// {1}{G}, Sacrifice this enchantment: Search your library for an Eldrazi card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FROM_BEYOND, "From Beyond", "{3}{G}")
        .devoid()
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::create_tokens(token("bfz", token_ids::ELDRAZI_SCION), 1),
            )
            .with_text("At the beginning of your upkeep, create a 1/1 colorless Eldrazi Scion creature token. It has \"Sacrifice this token: Add {C}.\""),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}"), Cost::SacrificeThis],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Eldrazi"),
                    1,
                    CardDestination::Hand,
                ),
            )
            .with_text("{1}{G}, Sacrifice this enchantment: Search your library for an Eldrazi card, reveal it, put it into your hand, then shuffle."),
        )
}
