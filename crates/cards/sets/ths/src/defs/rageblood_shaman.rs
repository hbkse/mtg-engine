use crate::ids::RAGEBLOOD_SHAMAN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Rageblood Shaman: Trample
// Other Minotaur creatures you control get +1/+1 and have trample.
pub fn card() -> CardDefinition {
    let others = || {
        ObjectFilter::creature()
            .you_control()
            .other()
            .subtype("Minotaur")
    };
    CardDefinition::creature(
        RAGEBLOOD_SHAMAN,
        "Rageblood Shaman",
        "{1}{R}{R}",
        &["Minotaur", "Shaman"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::anthem(others(), 1, 1))
    .with_ability(Ability::grant(others(), Keyword::Trample))
}
