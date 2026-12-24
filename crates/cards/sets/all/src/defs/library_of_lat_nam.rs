use crate::ids::LIBRARY_OF_LAT_NAM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Library of Lat-Nam: An opponent chooses one —
// • You draw three cards at the beginning of the next turn's upkeep.
// • You search your library for a card, put that card into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LIBRARY_OF_LAT_NAM, "Library of Lat-Nam", "{4}{U}")
        .modal(vec![
            (
                vec![],
                Effect::delayed(DelayedAt::NextUpkeep, Effect::draw(3)),
            ),
            (
                vec![],
                Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library(),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Hand,
                },
            ),
        ])
        .modes_chosen_by_opponent()
}
