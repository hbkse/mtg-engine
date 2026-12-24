use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

/// A Sword token: "a colorless Equipment artifact token named Sword with
/// \"Equipped creature gets +1/+1\" and equip {2}".
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Sword", &["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::equip("{2}"))
}
