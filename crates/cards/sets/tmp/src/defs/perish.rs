use crate::ids::PERISH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Perish: Destroy all green creatures. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PERISH, "Perish", "{2}{B}").spell(
        vec![],
        Effect::destroy_no_regeneration(Objects::Matching(
            ObjectFilter::creature().color(Color::Green),
        )),
    )
}
