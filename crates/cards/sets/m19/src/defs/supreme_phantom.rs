use crate::ids::SUPREME_PHANTOM;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Supreme Phantom: Flying
// Other Spirits you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUPREME_PHANTOM,
        "Supreme Phantom",
        "{1}{U}",
        &["Spirit"],
        1,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Spirit")
            .you_control()
            .other(),
        1,
        1,
    ))
}
