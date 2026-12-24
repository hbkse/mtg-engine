use crate::helpers::*;
use crate::ids::IRONFIST_CRUSHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Ironfist Crusher: This creature can block any number of creatures.
// Morph {3}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRONFIST_CRUSHER,
        "Ironfist Crusher",
        "{4}{W}",
        &["Human", "Soldier"],
        2,
        4,
    )
    .with_ability(restricted(
        ObjectFilter::attached_self(),
        Restriction::BlockAnyNumber,
    ))
    .with_ability(Ability::morph("{3}{W}"))
}
