use crate::ids::TORMENTED_SOUL;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Tormented Soul: This creature can't block and can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TORMENTED_SOUL, "Tormented Soul", "{B}", &["Spirit"], 1, 1)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        }))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        }))
}
