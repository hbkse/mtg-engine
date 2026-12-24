use crate::ids::BOREAL_SHELF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::ManaType;

// Boreal Shelf: This land enters tapped.
// {T}: Add {W} or {U}.
pub fn card() -> CardDefinition {
    CardDefinition::land(BOREAL_SHELF, "Boreal Shelf")
        .with_supertype(Supertype::Snow)
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::White,
            ManaType::Blue,
        ]))
}
