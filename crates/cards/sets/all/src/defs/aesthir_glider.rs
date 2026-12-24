use crate::ids::AESTHIR_GLIDER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Aesthir Glider: Flying
// This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AESTHIR_GLIDER,
        "Aesthir Glider",
        "{3}",
        &["Bird", "Construct"],
        2,
        1,
    )
    .also_type(mtg_engine_core::card::CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
}
