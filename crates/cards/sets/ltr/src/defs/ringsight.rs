use crate::helpers::*;
use crate::ids::RINGSIGHT;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, SharedQuality};

// Ringsight: The Ring tempts you. Search your library for a card that shares a color with a legendary creature you control, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RINGSIGHT, "Ringsight", "{1}{U}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ring_tempts_you(),
            // Rule 105.2c: a colorless card shares no color.
            Effect::search_library(
                ObjectFilter::card_in_library().shares(
                    SharedQuality::Color,
                    creatures_you_control().supertype(Supertype::Legendary),
                ),
                1,
                CardDestination::Hand,
            ),
        ]),
    )
}
