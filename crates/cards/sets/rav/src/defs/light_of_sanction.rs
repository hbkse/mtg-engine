use crate::helpers::*;
use crate::ids::LIGHT_OF_SANCTION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Light of Sanction: Prevent all damage that would be dealt to creatures you control by sources you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LIGHT_OF_SANCTION, "Light of Sanction", "{1}{W}{W}").with_ability(
        Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: Some(creatures_you_control()),
            to_player: None,
            from: Some(ObjectFilter::in_zone(FilterZone::Any).you_control()),
            amount: Default::default(),
            then: None,
        }),
    )
}
