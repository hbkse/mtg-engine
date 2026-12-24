use crate::helpers::*;
use crate::ids::SKELETAL_WURM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Skeletal Wurm: {B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKELETAL_WURM,
        "Skeletal Wurm",
        "{7}{B}",
        &["Skeleton", "Wurm"],
        7,
        6,
    )
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{B}: Regenerate this creature."),
    )
}
