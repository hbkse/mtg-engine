use crate::helpers::*;
use crate::ids::TRUE_FAITH_CENSER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// True-Faith Censer: Equipped creature gets +1/+1 and has vigilance.
// As long as equipped creature is a Human, it gets an additional +1/+0.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(TRUE_FAITH_CENSER, "True-Faith Censer", "{2}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
        .with_ability(Ability::as_long_as(
            one_exists(ObjectFilter::attached().subtype("Human")),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        ))
}
