use crate::helpers::search_basic_lands;
use crate::ids::DIG_UP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Dig Up: Cleave {1}{B}{B}{G} (You may cast this spell for its cleave cost. If you do, remove the words in square brackets.)
// Search your library for a [basic land] card, [reveal it,] put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DIG_UP, "Dig Up", "{G}")
        .spell(vec![], search_basic_lands(1, CardDestination::Hand))
        .with_cleave(
            "{1}{B}{B}{G}",
            vec![],
            Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Hand),
        )
}
