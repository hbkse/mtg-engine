use crate::ids::AMROU_KITHKIN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Amrou Kithkin: This creature can't be blocked by creatures with power 3 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AMROU_KITHKIN, "Amrou Kithkin", "{W}{W}", &["Kithkin"], 1, 1)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().min_power(3)),
        }))
}
