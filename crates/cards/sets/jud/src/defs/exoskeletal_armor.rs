use crate::helpers::*;
use crate::ids::EXOSKELETAL_ARMOR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Exoskeletal Armor: Enchant creature
// Enchanted creature gets +X/+X, where X is the number of creature cards in all graveyards.
pub fn card() -> CardDefinition {
    let dead = || count(ObjectFilter::card_in_graveyard().with_type(CardType::Creature));
    CardDefinition::aura(
        EXOSKELETAL_ARMOR,
        "Exoskeletal Armor",
        "{1}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: dead(),
        toughness: dead(),
    }))
}
