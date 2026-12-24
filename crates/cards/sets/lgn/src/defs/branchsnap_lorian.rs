use crate::ids::BRANCHSNAP_LORIAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Branchsnap Lorian: Trample
// Morph {G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRANCHSNAP_LORIAN,
        "Branchsnap Lorian",
        "{1}{G}{G}",
        &["Beast"],
        4,
        1,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::morph("{G}"))
}
