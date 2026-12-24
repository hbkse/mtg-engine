use crate::helpers::*;
use crate::ids::EMPYRIAL_ARMOR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Empyrial Armor: Enchant creature
// Enchanted creature gets +1/+1 for each card in your hand.
pub fn card() -> CardDefinition {
    let cards = || count(ObjectFilter::card_in_hand().you_own());
    CardDefinition::aura(
        EMPYRIAL_ARMOR,
        "Empyrial Armor",
        "{1}{W}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: cards(),
        toughness: cards(),
    }))
}
