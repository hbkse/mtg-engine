use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::{Haste, Trample, Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

/// Cragflame: a legendary colorless Equipment artifact token with "Equipped
/// creature gets +1/+1 and has vigilance, trample, and haste" and equip {2}.
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Cragflame", &["Equipment"])
        .legendary()
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Vigilance))
        .with_ability(Ability::grant(ObjectFilter::attached(), Trample))
        .with_ability(Ability::grant(ObjectFilter::attached(), Haste))
        .with_ability(Ability::equip("{2}"))
}
