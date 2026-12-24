use crate::helpers::*;
use crate::ids::LUMITHREAD_FIELD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Lumithread Field: Creatures you control get +0/+1.
// Morph {1}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LUMITHREAD_FIELD, "Lumithread Field", "{1}{W}")
        .with_ability(Ability::anthem(creatures_you_control(), 0, 1))
        .with_ability(Ability::morph("{1}{W}"))
}
