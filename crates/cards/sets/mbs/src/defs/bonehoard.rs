use crate::helpers::*;
use crate::ids::BONEHOARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Bonehoard: Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token, then attach this to it.)
// Equipped creature gets +X/+X, where X is the number of creature cards in all graveyards.
// Equip {2}
pub fn card() -> CardDefinition {
    let x = || count(ObjectFilter::card_in_graveyard().with_type(CardType::Creature));
    CardDefinition::artifact(BONEHOARD, "Bonehoard", "{4}")
        .with_subtypes(&["Equipment"])
        .with_ability(living_weapon())
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: x(),
            toughness: x(),
        }))
        .with_ability(Ability::equip("{2}"))
}
