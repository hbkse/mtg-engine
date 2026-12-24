use crate::ids::TUNE_THE_NARRATIVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Tune the Narrative: Draw a card. You get {E}{E} (two energy counters).
pub fn card() -> CardDefinition {
    CardDefinition::instant(TUNE_THE_NARRATIVE, "Tune the Narrative", "{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(1),
            Effect::energy(PlayerRef::Controller, 2),
        ]),
    )
}
