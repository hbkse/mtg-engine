use crate::ids::MYSTIC_OF_THE_HIDDEN_WAY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

use mtg_engine_core::target::*;

// Mystic of the Hidden Way: This creature can't be blocked.
// Morph {2}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYSTIC_OF_THE_HIDDEN_WAY,
        "Mystic of the Hidden Way",
        "{4}{U}",
        &["Human", "Monk"],
        3,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(Ability::morph("{2}{U}"))
}
