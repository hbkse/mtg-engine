use crate::ids::NEUROK_HOVERSAIL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Neurok Hoversail: Equipped creature has flying.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NEUROK_HOVERSAIL, "Neurok Hoversail", "{1}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{2}"))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
}
