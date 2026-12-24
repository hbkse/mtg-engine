use crate::helpers::*;
use crate::ids::MANAFORCE_MACE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Manaforce Mace: Domain — Equipped creature gets +1/+1 for each basic land type among lands you control.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(MANAFORCE_MACE, "Manaforce Mace", "{4}", "{3}").with_ability(
        Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: domain(),
            toughness: domain(),
        }),
    )
}
