use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

/// "A colorless Equipment artifact token named Stoneforged Blade. It has
/// indestructible, \"Equipped creature gets +5/+5 and has double strike,\"
/// and equip {0}."
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Stoneforged Blade", &["Equipment"])
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 5, 5))
        .with_ability(Ability::grant(
            ObjectFilter::attached(),
            Keyword::DoubleStrike,
        ))
        .with_ability(Ability::equip("{0}"))
}
