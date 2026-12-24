use crate::ids::LEECH_GAUNTLET;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Leech Gauntlet: Lifelink
// Equipped creature has lifelink.
// Reconfigure {4} ({4}: Attach to target creature you control; or unattach from a creature. Reconfigure only as a sorcery. While attached, this isn't a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEECH_GAUNTLET,
        "Leech Gauntlet",
        "{1}{B}",
        &["Equipment", "Leech"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Lifelink])
    .with_ability(Ability::grant(ObjectFilter::attached(), Lifelink))
    .with_reconfigure("{4}")
}
