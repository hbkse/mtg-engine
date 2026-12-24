use crate::ids::NEMESIS_MASK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Nemesis Mask: All creatures able to block equipped creature do so.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NEMESIS_MASK, "Nemesis Mask", "{3}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{3}"))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::AllAbleToBlockDoSo,
        }))
}
