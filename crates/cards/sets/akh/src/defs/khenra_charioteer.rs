use crate::helpers::*;
use crate::ids::KHENRA_CHARIOTEER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Khenra Charioteer: Trample
// Other creatures you control have trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KHENRA_CHARIOTEER,
        "Khenra Charioteer",
        "{1}{R}{G}",
        &["Jackal", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::grant(
        creatures_you_control().other(),
        Keyword::Trample,
    ))
}
