use crate::ids::CHARGING_SLATEBACK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Charging Slateback: This creature can't block.
// Morph {4}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHARGING_SLATEBACK,
        "Charging Slateback",
        "{4}{R}",
        &["Beast"],
        4,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(Ability::morph("{4}{R}"))
}
