use crate::ids::HEDGEWITCHS_MASK;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hedgewitch's Mask: Equipped creature gets +1/+1.
// Equipped creature can't be blocked by creatures with power 4 or greater.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HEDGEWITCHS_MASK, "Hedgewitch's Mask", "{W}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().min_power(4)),
        }))
}
