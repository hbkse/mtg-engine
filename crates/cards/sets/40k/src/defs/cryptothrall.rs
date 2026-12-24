use crate::helpers::*;
use crate::ids::CRYPTOTHRALL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::Predicate;

// Cryptothrall: Protector — Other artifact creatures you control have hexproof.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRYPTOTHRALL, "Cryptothrall", "{4}", &["Construct"], 3, 3)
        .also_type(CardType::Artifact)
        .with_ability(Ability::grant(
            creatures_you_control()
                .with(Predicate::Type(vec![CardType::Artifact]))
                .other(),
            Keyword::Hexproof,
        ))
}
