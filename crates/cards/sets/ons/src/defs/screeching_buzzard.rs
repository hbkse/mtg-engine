use crate::helpers::*;
use crate::ids::SCREECHING_BUZZARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Screeching Buzzard: Flying
// When this creature dies, each opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCREECHING_BUZZARD,
        "Screeching Buzzard",
        "{3}{B}",
        &["Bird"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            discard_for(1, PlayerRef::EachOpponent),
        )
        .with_text("When this creature dies, each opponent discards a card."),
    )
}
