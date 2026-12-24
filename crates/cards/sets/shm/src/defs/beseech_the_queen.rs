use crate::helpers::*;
use crate::ids::BESEECH_THE_QUEEN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Beseech the Queen: ({2/B} can be paid with any two mana or with {B}. This card's mana value is 6.)
// Search your library for a card with mana value less than or equal to the number of lands you control, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BESEECH_THE_QUEEN, "Beseech the Queen", "{2/B}{2/B}{2/B}").spell(
        vec![],
        Effect::search_library(
            // The number of lands is counted as the search happens (608.2h).
            ObjectFilter::card_in_library().max_mana_value_amount(count(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )),
            1,
            CardDestination::Hand,
        ),
    )
}
