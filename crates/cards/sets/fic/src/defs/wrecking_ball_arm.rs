use crate::helpers::*;
use crate::ids::WRECKING_BALL_ARM;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Wrecking Ball Arm: Equipped creature has base power and toughness 7/7 and can't be blocked by creatures with power 2 or less.
// Equip legendary creature {3}
// Equip {7}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WRECKING_BALL_ARM, "Wrecking Ball Arm", "{2}")
        .legendary()
        .with_subtypes(&["Equipment"])
        .with_ability(becomes(CharacteristicChanges {
            set_base_pt: Some((7, 7)),
            ..Default::default()
        }))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
        }))
        .with_ability(Ability::EquipQuality {
            cost: cost("{3}"),
            filter: ObjectFilter::creature().supertype(Supertype::Legendary),
        })
        .with_ability(Ability::equip("{7}"))
}
