use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

/// Neuroflux Heirloom: a colorless Equipment artifact token with "Equipped
/// creature gets +1/+1" and equip {2}.
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Neuroflux Heirloom", &["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::equip("{2}"))
}
