use crate::ids::NATURES_RUIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Nature's Ruin: Destroy all green creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NATURES_RUIN, "Nature's Ruin", "{2}{B}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::creature().color(Color::Green),
        )),
    )
}
