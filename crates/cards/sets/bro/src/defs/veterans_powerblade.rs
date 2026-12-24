use crate::ids::VETERANS_POWERBLADE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Veteran's Powerblade: Equipped creature gets +2/+0.
// Equip Soldier {W}
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VETERANS_POWERBLADE, "Veteran's Powerblade", "{3}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::EquipQuality {
            cost: ManaCost::parse("{W}").unwrap(),
            filter: ObjectFilter::creature().subtype("Soldier"),
        })
        .with_ability(Ability::equip("{2}"))
}
