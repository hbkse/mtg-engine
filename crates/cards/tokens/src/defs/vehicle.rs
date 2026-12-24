use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

/// "A 3/2 colorless Vehicle artifact token with crew 1".
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Vehicle", &["Vehicle"])
        .with_pt(3, 2)
        .with_ability(Ability::crew(1))
}
