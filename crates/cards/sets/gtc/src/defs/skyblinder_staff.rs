use crate::ids::SKYBLINDER_STAFF;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Skyblinder Staff: Equipped creature gets +1/+0 and can't be blocked by creatures with flying.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SKYBLINDER_STAFF, "Skyblinder Staff", "{1}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        // Rule 509.1b.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBeBlockedBy(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            ),
        }))
}
