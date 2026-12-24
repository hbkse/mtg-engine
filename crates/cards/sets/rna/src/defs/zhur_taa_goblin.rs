use crate::ids::ZHUR_TAA_GOBLIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
// Zhur-Taa Goblin: Riot (This creature enters with your choice of a +1/+1 counter or haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZHUR_TAA_GOBLIN,
        "Zhur-Taa Goblin",
        "{R}{G}",
        &["Goblin", "Berserker"],
        2,
        2,
    )
    .with_ability(Ability::riot())
}
