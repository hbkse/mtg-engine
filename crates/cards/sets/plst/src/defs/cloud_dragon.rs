use crate::ids::CLOUD_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Cloud Dragon: Flying
// This creature can block only creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOUD_DRAGON,
        "Cloud Dragon",
        "{5}{U}",
        &["Illusion", "Dragon"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::can_block_only(
            ObjectFilter::creature().with_keyword(Keyword::Flying),
        ),
    }))
}
