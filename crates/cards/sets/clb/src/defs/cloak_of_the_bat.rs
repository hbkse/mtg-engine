use crate::ids::CLOAK_OF_THE_BAT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Cloak of the Bat: Equipped creature has flying and haste.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CLOAK_OF_THE_BAT, "Cloak of the Bat", "{2}", "{2}")
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
}
