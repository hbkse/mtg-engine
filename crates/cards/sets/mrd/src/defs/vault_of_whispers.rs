use crate::ids::VAULT_OF_WHISPERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::mana::ManaType;

// Vault of Whispers: {T}: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(VAULT_OF_WHISPERS, "Vault of Whispers")
        .also_type(CardType::Artifact)
        .with_ability(Ability::tap_for_mana(ManaType::Black))
}
