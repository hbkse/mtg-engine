use crate::ids::RISHADAN_AIRSHIP;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Rishadan Airship: Flying
// This creature can block only creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RISHADAN_AIRSHIP,
        "Rishadan Airship",
        "{2}{U}",
        &["Human", "Pirate"],
        3,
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
