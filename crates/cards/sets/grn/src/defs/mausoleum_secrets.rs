use crate::helpers::*;
use crate::ids::MAUSOLEUM_SECRETS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Mausoleum Secrets: Undergrowth — Search your library for a black card with mana value less than or equal to the number of creature cards in your graveyard, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAUSOLEUM_SECRETS, "Mausoleum Secrets", "{1}{B}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library()
                .color(Color::Black)
                .max_mana_value_amount(undergrowth()),
            1,
            CardDestination::Hand,
        ),
    )
}
