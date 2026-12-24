use crate::helpers::*;
use crate::ids::BUMBLEFLOWERS_SHAREPOT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bumbleflower's Sharepot: When this artifact enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// {5}, {T}, Sacrifice this artifact: Destroy target nonland permanent. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BUMBLEFLOWERS_SHAREPOT, "Bumbleflower's Sharepot", "{2}")
        .with_ability(
            Ability::when_enters(create_food())
                .with_text("When this artifact enters, create a Food token."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{5}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(nonland_permanent())],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{5}, {T}, Sacrifice this artifact: Destroy target nonland permanent. Activate only as a sorcery."),
        )
}
