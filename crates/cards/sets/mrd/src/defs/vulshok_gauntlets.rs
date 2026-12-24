use crate::ids::VULSHOK_GAUNTLETS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Vulshok Gauntlets: Equipped creature gets +4/+2 and doesn't untap during its controller's untap step.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VULSHOK_GAUNTLETS, "Vulshok Gauntlets", "{2}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{3}"))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 2))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::DoesntUntap,
        }))
}
