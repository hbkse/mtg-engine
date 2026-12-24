use crate::ids::RAGING_KRONCH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Raging Kronch: This creature can't attack alone.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAGING_KRONCH, "Raging Kronch", "{2}{R}", &["Beast"], 4, 3)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::cant_attack_alone(),
        }))
}
