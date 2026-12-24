use crate::ids::ELFHAME_PALACE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Elfhame Palace: This land enters tapped.
// {T}: Add {G} or {W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(ELFHAME_PALACE, "Elfhame Palace")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[Green, White]))
}
