use crate::ids::DEFENESTRATED_PHANTOM;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Defenestrated Phantom: Flying
// Disguise {4}{W} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEFENESTRATED_PHANTOM,
        "Defenestrated Phantom",
        "{4}{W}{W}",
        &["Spirit"],
        4,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::disguise("{4}{W}"))
}
