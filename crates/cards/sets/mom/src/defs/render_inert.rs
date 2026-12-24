use crate::ids::RENDER_INERT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Render Inert: Remove up to five counters from target permanent.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RENDER_INERT, "Render Inert", "{2}{B}").spell(
        vec![TargetSpec::permanent()],
        Effect::seq(vec![
            Effect::remove_up_to_counters(Objects::Target(0), 5),
            Effect::draw(1),
        ]),
    )
}
