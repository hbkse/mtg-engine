use crate::ids::HERALD_OF_SERRA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Herald of Serra: Flying, vigilance
// Echo {2}{W}{W} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERALD_OF_SERRA,
        "Herald of Serra",
        "{2}{W}{W}",
        &["Angel"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(Ability::echo("{2}{W}{W}"))
}
