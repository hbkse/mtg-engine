use crate::helpers::*;
use crate::ids::SCHOLAR_OF_ATHREOS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Scholar of Athreos: {2}{B}: Each opponent loses 1 life. You gain life equal to the life lost this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCHOLAR_OF_ATHREOS,
        "Scholar of Athreos",
        "{2}{W}",
        &["Human", "Cleric"],
        1,
        4,
    )
    .with_ability(
        Ability::activated(vec![mana("{2}{B}")], vec![], drain(1)).with_text(
            "{2}{B}: Each opponent loses 1 life. You gain life equal to the life lost this way.",
        ),
    )
}
