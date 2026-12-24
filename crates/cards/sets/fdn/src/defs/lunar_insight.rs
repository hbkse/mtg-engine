use crate::helpers::*;
use crate::ids::LUNAR_INSIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};

// Lunar Insight: Draw a card for each different mana value among nonland permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LUNAR_INSIGHT, "Lunar Insight", "{2}{U}").spell(
        vec![],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::Aggregate {
                over: Objects::Matching(nonland_permanent().you_control()),
                what: Aggregate::DistinctManaValues,
            },
        },
    )
}
