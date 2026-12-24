use crate::ids::DESERT_CERODON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Desert Cerodon: Cycling {R} ({R}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DESERT_CERODON, "Desert Cerodon", "{5}{R}", &["Beast"], 6, 4)
        .with_ability(Ability::cycling("{R}"))
}
