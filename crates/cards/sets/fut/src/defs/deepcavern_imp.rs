use crate::ids::DEEPCAVERN_IMP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Deepcavern Imp: Flying, haste
// Echo—Discard a card. (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEPCAVERN_IMP,
        "Deepcavern Imp",
        "{2}{B}",
        &["Imp", "Rebel"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(Ability::echo_with(
        ResolutionCost::Discard { count: 1 },
        "Echo—Discard a card.",
    ))
}
