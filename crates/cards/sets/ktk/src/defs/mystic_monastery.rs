use crate::ids::MYSTIC_MONASTERY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Blue, Red, White};

// Mystic Monastery: This land enters tapped.
// {T}: Add {U}, {R}, or {W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(MYSTIC_MONASTERY, "Mystic Monastery")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Blue, Red, White]))
}
