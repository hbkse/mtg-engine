use crate::ids::ARCTIC_FLATS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::mana::ManaType;

// Arctic Flats: This land enters tapped.
// {T}: Add {G} or {W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(ARCTIC_FLATS, "Arctic Flats")
        .with_supertype(Supertype::Snow)
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Green,
            ManaType::White,
        ]))
}
