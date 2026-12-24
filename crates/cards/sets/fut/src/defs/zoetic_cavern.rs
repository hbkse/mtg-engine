use crate::ids::ZOETIC_CAVERN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Zoetic Cavern: {T}: Add {C}.
// Morph {2} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::land(ZOETIC_CAVERN, "Zoetic Cavern")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(Ability::morph("{2}"))
}
