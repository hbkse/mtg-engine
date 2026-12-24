use crate::ids::VIRTUES_RUIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Virtue's Ruin: Destroy all white creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VIRTUES_RUIN, "Virtue's Ruin", "{2}{B}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::creature().color(Color::White),
        )),
    )
}
