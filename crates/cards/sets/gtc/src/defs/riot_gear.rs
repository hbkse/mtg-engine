use crate::ids::RIOT_GEAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Riot Gear: Equipped creature gets +1/+2.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(RIOT_GEAR, "Riot Gear", "{2}", "{2}").with_ability(Ability::anthem(
        ObjectFilter::attached(),
        1,
        2,
    ))
}
