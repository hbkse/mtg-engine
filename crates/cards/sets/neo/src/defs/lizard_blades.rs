use crate::ids::LIZARD_BLADES;
use mtg_engine_core::ability::{Ability, Keyword::DoubleStrike};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Lizard Blades: Double strike
// Equipped creature has double strike.
// Reconfigure {2} ({2}: Attach to target creature you control; or unattach from a creature. Reconfigure only as a sorcery. While attached, this isn't a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIZARD_BLADES,
        "Lizard Blades",
        "{1}{R}",
        &["Equipment", "Lizard"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[DoubleStrike])
    .with_ability(Ability::grant(ObjectFilter::attached(), DoubleStrike))
    .with_reconfigure("{2}")
}
