use crate::ids::RIPTIDE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Riptide: Tap all blue creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RIPTIDE, "Riptide", "{U}").spell(
        vec![],
        Effect::Tap(Objects::Matching(
            ObjectFilter::creature().color(Color::Blue),
        )),
    )
}
