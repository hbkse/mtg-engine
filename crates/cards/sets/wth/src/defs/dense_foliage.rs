use crate::ids::DENSE_FOLIAGE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Dense Foliage: Creatures can't be the targets of spells.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DENSE_FOLIAGE, "Dense Foliage", "{2}{G}").with_ability(
        Ability::Static(StaticAbility::CantBeTargeted {
            filter: ObjectFilter::creature(),
            spells: Some(ObjectFilter::spell()),
            abilities: None,
        }),
    )
}
