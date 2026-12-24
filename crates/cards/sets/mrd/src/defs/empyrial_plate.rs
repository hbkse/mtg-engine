use crate::helpers::*;
use crate::ids::EMPYRIAL_PLATE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Empyrial Plate: Equipped creature gets +1/+1 for each card in your hand.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EMPYRIAL_PLATE, "Empyrial Plate", "{2}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{2}"))
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: cards_in_your_hand(),
            toughness: cards_in_your_hand(),
        }))
}
