use crate::ids::BLINDING_LIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Blinding Light: Tap all nonwhite creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLINDING_LIGHT, "Blinding Light", "{2}{W}").spell(
        vec![],
        Effect::Tap(Objects::Matching(
            ObjectFilter::creature().not_color(Color::White),
        )),
    )
}
