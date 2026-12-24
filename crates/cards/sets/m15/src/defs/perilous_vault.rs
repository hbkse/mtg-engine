use crate::helpers::*;
use crate::ids::PERILOUS_VAULT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Perilous Vault: {5}, {T}, Exile this artifact: Exile all nonland permanents.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PERILOUS_VAULT, "Perilous Vault", "{4}").with_ability(
        Ability::activated(
            vec![mana("{5}"), Cost::Tap, Cost::ExileThis],
            vec![],
            Effect::exile(Objects::Matching(nonland_permanent())),
        )
        .with_text("{5}, {T}, Exile this artifact: Exile all nonland permanents."),
    )
}
