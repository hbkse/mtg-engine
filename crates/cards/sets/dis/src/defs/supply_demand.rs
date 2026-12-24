use crate::helpers::*;
use crate::ids::SUPPLY_DEMAND;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Supply // Demand
// Supply ({X}{G}{W}, Sorcery): Create X 1/1 green Saproling creature tokens.
// Demand ({1}{W}{U}, Sorcery): Search your library for a multicolored card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    let id = SUPPLY_DEMAND;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Supply", "{X}{G}{W}").spell(
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("dis", token_ids::SAPROLING),
                Amount::X,
            ),
        ),
        CardDefinition::sorcery(id, "Demand", "{1}{W}{U}").spell(
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().multicolored(),
                1,
                CardDestination::Hand,
            ),
        ),
    )
}
