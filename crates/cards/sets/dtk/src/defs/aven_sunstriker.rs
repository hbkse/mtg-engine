use crate::ids::AVEN_SUNSTRIKER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Aven Sunstriker: Flying
// Double strike (This creature deals both first-strike and regular combat damage.)
// Megamorph {4}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_SUNSTRIKER,
        "Aven Sunstriker",
        "{1}{W}{W}",
        &["Bird", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying, Keyword::DoubleStrike])
    .with_ability(Ability::megamorph("{4}{W}"))
}
