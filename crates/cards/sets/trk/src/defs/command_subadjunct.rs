use crate::helpers::*;
use crate::ids::COMMAND_SUBADJUNCT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::Predicate;

// Command Subadjunct: Artifact creatures you control have vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COMMAND_SUBADJUNCT,
        "Command Subadjunct",
        "{W}",
        &["Borg"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::grant(
        creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
        Keyword::Vigilance,
    ))
}
