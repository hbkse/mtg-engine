use crate::ids::SIMIAN_GRUNTS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Simian Grunts: Flash
// Echo {2}{G} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SIMIAN_GRUNTS, "Simian Grunts", "{2}{G}", &["Ape"], 3, 4)
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::echo("{2}{G}"))
}
