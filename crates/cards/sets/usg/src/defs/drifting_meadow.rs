use crate::ids::DRIFTING_MEADOW;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Drifting Meadow: This land enters tapped.
// {T}: Add {W}.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(DRIFTING_MEADOW, "Drifting Meadow")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_ability(Ability::cycling("{2}"))
}
