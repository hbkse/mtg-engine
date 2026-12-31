use crate::helpers::*;
use crate::ids::WARGATE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wargate: Search your library for a permanent card with mana value X or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WARGATE, "Wargate", "{X}{G}{W}{U}").spell(
        vec![],
        Effect::search_library(
            ObjectFilter::card_in_library()
                .any_type(&CardType::PERMANENT_TYPES)
                .max_mana_value_amount(Amount::X),
            1,
            CardDestination::Battlefield,
        ),
    )
}
