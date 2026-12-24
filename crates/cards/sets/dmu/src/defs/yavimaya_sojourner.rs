use crate::helpers::*;
use crate::ids::YAVIMAYA_SOJOURNER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Yavimaya Sojourner: Domain — This spell costs {1} less to cast for each basic land type among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YAVIMAYA_SOJOURNER,
        "Yavimaya Sojourner",
        "{7}{G}",
        &["Treefolk"],
        4,
        6,
    )
    // Rule 118.7a: reduces generic mana only.
    .with_ability(Ability::CostsLessBy(domain()))
}
