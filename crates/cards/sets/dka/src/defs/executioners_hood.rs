use crate::ids::EXECUTIONERS_HOOD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Executioner's Hood: Equipped creature has intimidate. (This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(EXECUTIONERS_HOOD, "Executioner's Hood", "{2}", "{2}").with_ability(
        Ability::grant(ObjectFilter::attached(), Keyword::Intimidate),
    )
}
