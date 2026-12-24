use crate::ids::ALPINE_GRIZZLY;
use mtg_engine_core::card::*;

// Alpine Grizzly:
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALPINE_GRIZZLY, "Alpine Grizzly", "{2}{G}", &["Bear"], 4, 2)
}
