use crate::ids::CRYPT_CREEPER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crypt Creeper: Sacrifice this creature: Exile target card from a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRYPT_CREEPER, "Crypt Creeper", "{1}{B}", &["Zombie"], 2, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("Sacrifice this creature: Exile target card from a graveyard."),
        )
}
