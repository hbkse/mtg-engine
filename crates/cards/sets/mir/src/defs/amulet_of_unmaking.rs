use crate::helpers::*;
use crate::ids::AMULET_OF_UNMAKING;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Amulet of Unmaking: {5}, {T}, Exile this artifact: Exile target artifact, creature, or land. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AMULET_OF_UNMAKING, "Amulet of Unmaking", "{5}").with_ability(
        Ability::activated_sorcery(
            vec![mana("{5}"), Cost::Tap, Cost::ExileThis],
            vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
                CardType::Artifact,
                CardType::Creature,
                CardType::Land,
            ]))],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("{5}, {T}, Exile this artifact: Exile target artifact, creature, or land. Activate only as a sorcery."),
    )
}
