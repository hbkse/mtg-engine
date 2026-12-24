use crate::ids::TRANQUIL_THICKET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;

// Tranquil Thicket: This land enters tapped.
// {T}: Add {G}.
// Cycling {G} ({G}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(TRANQUIL_THICKET, "Tranquil Thicket")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Green))
        .with_ability(Ability::cycling("{G}"))
}
