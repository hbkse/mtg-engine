use crate::helpers::*;
use crate::ids::NYLEAS_FORERUNNER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};

// Nylea's Forerunner: Trample
// Other creatures you control have trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NYLEAS_FORERUNNER,
        "Nylea's Forerunner",
        "{4}{G}",
        &["Beast"],
        5,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::grant(
        creatures_you_control().other(),
        Keyword::Trample,
    ))
}
