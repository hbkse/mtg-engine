use crate::ids::FORGOTTEN_CAVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;

// Forgotten Cave: This land enters tapped.
// {T}: Add {R}.
// Cycling {R} ({R}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(FORGOTTEN_CAVE, "Forgotten Cave")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Red))
        .with_ability(Ability::cycling("{R}"))
}
