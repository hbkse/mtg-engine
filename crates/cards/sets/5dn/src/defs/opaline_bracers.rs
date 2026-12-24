use crate::helpers::*;
use crate::ids::OPALINE_BRACERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Opaline Bracers: Sunburst (This artifact enters with a charge counter on it for each color of mana spent to cast it.)
// Equipped creature gets +X/+X, where X is the number of charge counters on this Equipment.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(OPALINE_BRACERS, "Opaline Bracers", "{4}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{2}"))
        .sunburst()
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: charge_counters(),
            toughness: charge_counters(),
        }))
}
