use crate::helpers::*;
use crate::ids::PARADISE_MANTLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Paradise Mantle: Equipped creature has "{T}: Add one mana of any color."
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PARADISE_MANTLE, "Paradise Mantle", "{0}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{1}"))
        .with_ability(have(
            ObjectFilter::attached(),
            Ability::tap_for_mana_of_choice(&all_colors()),
        ))
}
