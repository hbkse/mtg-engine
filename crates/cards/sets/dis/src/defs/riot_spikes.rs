use crate::ids::RIOT_SPIKES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Riot Spikes: ({B/R} can be paid with either {B} or {R}.)
// Enchant creature
// Enchanted creature gets +2/-1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        RIOT_SPIKES,
        "Riot Spikes",
        "{B/R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, -1))
}
