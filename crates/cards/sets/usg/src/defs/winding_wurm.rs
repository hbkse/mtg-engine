use crate::ids::WINDING_WURM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Winding Wurm: Echo {4}{G} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WINDING_WURM, "Winding Wurm", "{4}{G}", &["Wurm"], 6, 6)
        .with_ability(Ability::echo("{4}{G}"))
}
