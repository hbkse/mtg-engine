use crate::helpers::*;
use crate::ids::GUARDIANS_OF_OBORO;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Guardians of Oboro: Defender
// Modified creatures you control can attack as though they didn't have defender. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARDIANS_OF_OBORO,
        "Guardians of Oboro",
        "{2}{U}",
        &["Moonfolk", "Samurai"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::Static(StaticAbility::AttackAsThoughNoDefender {
        filter: creatures_you_control().modified(true),
    }))
}
