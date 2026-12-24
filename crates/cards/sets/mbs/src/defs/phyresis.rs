use crate::ids::PHYRESIS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Phyresis: Enchant creature
// Enchanted creature has infect. (It deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(PHYRESIS, "Phyresis", "{1}{B}", ObjectFilter::creature())
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Infect))
}
