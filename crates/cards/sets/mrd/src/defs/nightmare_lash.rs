use crate::helpers::*;
use crate::ids::NIGHTMARE_LASH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Nightmare Lash: Equipped creature gets +1/+1 for each Swamp you control.
// Equip—Pay 3 life. (Pay 3 life: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    let swamps = || count(land().subtype("Swamp").you_control());
    CardDefinition::artifact(NIGHTMARE_LASH, "Nightmare Lash", "{4}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: swamps(),
            toughness: swamps(),
        }))
        .with_ability(Ability::equip_with(
            vec![Cost::PayLife(3)],
            "Pay 3 life",
            false,
        ))
}
