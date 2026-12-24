use crate::ids::LIGHTNING_GREAVES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Lightning Greaves: Equipped creature has haste and shroud. (It can't be the target of spells or abilities.)
// Equip {0}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LIGHTNING_GREAVES, "Lightning Greaves", "{2}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{0}"))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Shroud))
}
