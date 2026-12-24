use crate::helpers::*;
use crate::ids::RABID_BLOODSUCKER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Rabid Bloodsucker: Flying (This creature can't be blocked except by creatures with flying or reach.)
// When this creature enters, each player loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RABID_BLOODSUCKER,
        "Rabid Bloodsucker",
        "{4}{B}",
        &["Vampire"],
        3,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(lose(2, PlayerRef::EachPlayer))
            .with_text("When this creature enters, each player loses 2 life."),
    )
}
