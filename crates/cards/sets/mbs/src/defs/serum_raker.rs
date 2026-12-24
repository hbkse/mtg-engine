use crate::helpers::*;
use crate::ids::SERUM_RAKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Serum Raker: Flying
// When this creature dies, each player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERUM_RAKER,
        "Serum Raker",
        "{2}{U}{U}",
        &["Phyrexian", "Drake"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_dies(discard_for(1, PlayerRef::EachPlayer))
            .with_text("When this creature dies, each player discards a card."),
    )
}
