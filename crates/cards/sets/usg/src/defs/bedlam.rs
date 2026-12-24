use crate::ids::BEDLAM;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bedlam: Creatures can't block.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BEDLAM, "Bedlam", "{2}{R}{R}").with_ability(Ability::Static(
        StaticAbility::Restriction {
            filter: ObjectFilter::creature(),
            restriction: Restriction::CantBlock,
        },
    ))
}
