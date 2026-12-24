use crate::ids::VORRAC_BATTLEHORNS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Vorrac Battlehorns: Equipped creature has trample and can't be blocked by more than one creature.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VORRAC_BATTLEHORNS, "Vorrac Battlehorns", "{2}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{1}"))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::MaxBlockers(1),
        }))
}
