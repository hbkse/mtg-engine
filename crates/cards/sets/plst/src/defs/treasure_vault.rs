use crate::helpers::*;
use crate::ids::TREASURE_VAULT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Treasure Vault: {T}: Add {C}.
// {X}{X}, {T}, Sacrifice this land: Create X Treasure tokens.
pub fn card() -> CardDefinition {
    CardDefinition::land(TREASURE_VAULT, "Treasure Vault")
        .also_type(CardType::Artifact)
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{X}{X}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("afr", token_ids::TREASURE),
                    Amount::X,
                ),
            )
            .with_text("{X}{X}, {T}, Sacrifice this land: Create X Treasure tokens."),
        )
}
