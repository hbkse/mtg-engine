use crate::ids::HERALDS_OF_TZEENTCH;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;

// Heralds of Tzeentch: Flying
// Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERALDS_OF_TZEENTCH,
        "Heralds of Tzeentch",
        "{4}{U}",
        &["Demon"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::cascade())
}
