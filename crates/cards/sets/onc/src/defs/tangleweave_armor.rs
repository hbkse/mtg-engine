use crate::helpers::*;
use crate::ids::TANGLEWEAVE_ARMOR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Tangleweave Armor: Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token, then attach this to it.)
// Equipped creature gets +X/+X, where X is the greatest mana value among your commanders.
// Equip {4}
pub fn card() -> CardDefinition {
    let greatest = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).commander().you_own()),
        what: Aggregate::GreatestManaValue,
    };
    CardDefinition::equipment(TANGLEWEAVE_ARMOR, "Tangleweave Armor", "{2}{G}{G}", "{4}")
        .with_ability(living_weapon())
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: greatest(),
            toughness: greatest(),
        }))
}
