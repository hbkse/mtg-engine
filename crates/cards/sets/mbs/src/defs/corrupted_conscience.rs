use crate::ids::CORRUPTED_CONSCIENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Corrupted Conscience: Enchant creature
// You control enchanted creature.
// Enchanted creature has infect. (It deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CORRUPTED_CONSCIENCE,
        "Corrupted Conscience",
        "{3}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Infect))
}
