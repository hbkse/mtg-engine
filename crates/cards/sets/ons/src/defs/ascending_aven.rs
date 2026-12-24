use crate::helpers::*;
use crate::ids::ASCENDING_AVEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Ascending Aven: Flying
// This creature can block only creatures with flying.
// Morph {2}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASCENDING_AVEN,
        "Ascending Aven",
        "{2}{U}{U}",
        &["Bird", "Soldier"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(restricted(
        ObjectFilter::attached_self(),
        Restriction::can_block_only(ObjectFilter::creature().with_keyword(Keyword::Flying)),
    ))
    .with_ability(Ability::morph("{2}{U}"))
}
