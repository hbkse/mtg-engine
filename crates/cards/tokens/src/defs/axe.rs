use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

/// An Axe token: "a colorless Equipment artifact token named Axe with
/// \"Equipped creature gets +1/+0\" and equip {2}".
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Axe", &["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::equip("{2}"))
}
