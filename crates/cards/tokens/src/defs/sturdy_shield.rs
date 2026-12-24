use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

/// A Sturdy Shield token: "a colorless Equipment artifact token named
/// Sturdy Shield with \"Equipped creature gets +1/+2\" and equip {2}".
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Sturdy Shield", &["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
        .with_ability(Ability::equip("{2}"))
}
