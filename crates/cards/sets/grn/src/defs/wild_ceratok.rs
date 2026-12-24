use crate::ids::WILD_CERATOK;
use mtg_engine_core::card::CardDefinition;

// Wild Ceratok:
pub fn card() -> CardDefinition {
    CardDefinition::creature(WILD_CERATOK, "Wild Ceratok", "{3}{G}", &["Rhino"], 4, 3)
}
