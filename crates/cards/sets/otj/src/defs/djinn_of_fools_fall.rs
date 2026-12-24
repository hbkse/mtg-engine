use crate::ids::DJINN_OF_FOOLS_FALL;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;

// Djinn of Fool's Fall: Flying
// Plot {3}{U} (You may pay {3}{U} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DJINN_OF_FOOLS_FALL,
        "Djinn of Fool's Fall",
        "{4}{U}",
        &["Djinn"],
        4,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::plot("{3}{U}"))
}
