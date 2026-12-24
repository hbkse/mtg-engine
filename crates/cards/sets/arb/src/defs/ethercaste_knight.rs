use crate::ids::ETHERCASTE_KNIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};

// Ethercaste Knight: Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETHERCASTE_KNIGHT,
        "Ethercaste Knight",
        "{W}{U}",
        &["Human", "Knight"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::exalted())
}
