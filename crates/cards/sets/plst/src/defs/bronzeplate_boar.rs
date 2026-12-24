use crate::ids::BRONZEPLATE_BOAR;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Bronzeplate Boar: Trample
// Equipped creature gets +3/+2 and has trample.
// Reconfigure {5} ({5}: Attach to target creature you control; or unattach from a creature. Reconfigure only as a sorcery. While attached, this isn't a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRONZEPLATE_BOAR,
        "Bronzeplate Boar",
        "{2}{R}",
        &["Equipment", "Boar"],
        3,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Trample])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Trample))
    .with_reconfigure("{5}")
}
