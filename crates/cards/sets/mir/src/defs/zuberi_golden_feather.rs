use crate::ids::ZUBERI_GOLDEN_FEATHER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Zuberi, Golden Feather: Flying
// Other Griffin creatures get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZUBERI_GOLDEN_FEATHER,
        "Zuberi, Golden Feather",
        "{4}{W}",
        &["Griffin"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::anthem(
        ObjectFilter::creature().subtype("Griffin").other(),
        1,
        1,
    ))
}
