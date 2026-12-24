use crate::ids::SPLIT_UP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Split Up: Choose one —
// • Destroy all tapped creatures.
// • Destroy all untapped creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPLIT_UP, "Split Up", "{1}{W}{W}").modal_choose(
        1,
        false,
        vec![
            (
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::creature().tapped(true))),
            ),
            (
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::creature().tapped(false))),
            ),
        ],
    )
}
