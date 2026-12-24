use crate::ids::SKYWINDER_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Skywinder Drake: Flying
// This creature can block only creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYWINDER_DRAKE,
        "Skywinder Drake",
        "{2}{U}",
        &["Drake"],
        3,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::can_block_only(ObjectFilter::creature().with_keyword(Flying)),
    }))
}
