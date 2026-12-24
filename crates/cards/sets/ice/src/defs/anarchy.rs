use crate::ids::ANARCHY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Anarchy: Destroy all white permanents.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ANARCHY, "Anarchy", "{2}{R}{R}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().color(Color::White),
        )),
    )
}
