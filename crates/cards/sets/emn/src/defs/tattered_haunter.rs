use crate::ids::TATTERED_HAUNTER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Tattered Haunter: Flying
// This creature can block only creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TATTERED_HAUNTER,
        "Tattered Haunter",
        "{1}{U}",
        &["Spirit"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::can_block_only(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        ),
    }))
}
