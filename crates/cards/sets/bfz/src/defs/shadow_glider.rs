use crate::ids::SHADOW_GLIDER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Shadow Glider: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHADOW_GLIDER,
        "Shadow Glider",
        "{2}{W}",
        &["Kor", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
}
