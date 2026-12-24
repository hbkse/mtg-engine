use crate::ids::BELOVED_PRINCESS;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Beloved Princess: Lifelink
// This creature can't be blocked by creatures with power 3 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELOVED_PRINCESS,
        "Beloved Princess",
        "{W}",
        &["Human", "Noble"],
        1,
        1,
    )
    .with_keywords(&[Lifelink])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().min_power(3)),
    }))
}
