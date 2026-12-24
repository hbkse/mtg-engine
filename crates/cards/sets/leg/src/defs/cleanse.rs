use crate::ids::CLEANSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Cleanse: Destroy all black creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CLEANSE, "Cleanse", "{2}{W}{W}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::creature().color(Color::Black),
        )),
    )
}
