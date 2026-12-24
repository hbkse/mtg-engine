use crate::helpers::*;
use crate::ids::HERALD_OF_DROMOKA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Herald of Dromoka: Vigilance
// Other Warrior creatures you control have vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERALD_OF_DROMOKA,
        "Herald of Dromoka",
        "{1}{W}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::grant(
        creatures_you_control().subtype("Warrior").other(),
        Keyword::Vigilance,
    ))
}
