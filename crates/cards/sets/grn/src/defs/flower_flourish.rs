use crate::helpers::*;
use crate::ids::FLOWER_FLOURISH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Flower // Flourish
// Flower ({G/W}, Sorcery): Search your library for a basic Forest or Plains card, reveal it, put it into your hand, then shuffle.
// Flourish ({4}{G}{W}, Sorcery): Creatures you control get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    let id = FLOWER_FLOURISH;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Flower", "{G/W}").spell(
            vec![],
            Effect::search_library(
                ObjectFilter::basic_land_card_in_library().any_of(vec![
                    ObjectFilter::card_in_library().subtype("Forest"),
                    ObjectFilter::card_in_library().subtype("Plains"),
                ]),
                1,
                CardDestination::Hand,
            ),
        ),
        CardDefinition::sorcery(id, "Flourish", "{4}{G}{W}").spell(vec![], pump_team(2, 2)),
    )
}
