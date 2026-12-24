use crate::ids::HEAP_DOLL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Heap Doll: Sacrifice this creature: Exile target card from a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HEAP_DOLL, "Heap Doll", "{1}", &["Scarecrow"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("Sacrifice this creature: Exile target card from a graveyard."),
        )
}
