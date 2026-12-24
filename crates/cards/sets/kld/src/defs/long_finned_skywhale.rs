use crate::ids::LONG_FINNED_SKYWHALE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Long-Finned Skywhale: Flying
// This creature can block only creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LONG_FINNED_SKYWHALE,
        "Long-Finned Skywhale",
        "{2}{U}{U}",
        &["Whale"],
        4,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::can_block_only(ObjectFilter::creature().with_keyword(Flying)),
    }))
}
