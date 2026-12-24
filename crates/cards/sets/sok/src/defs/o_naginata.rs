use crate::ids::O_NAGINATA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// O-Naginata: This Equipment can be attached only to a creature with power 3 or greater.
// Equipped creature gets +3/+0 and has trample.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(O_NAGINATA, "O-Naginata", "{1}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{2}"))
        .with_ability(Ability::Static(StaticAbility::AttachOnlyTo(
            ObjectFilter::creature().min_power(3),
        )))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
}
