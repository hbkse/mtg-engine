use crate::helpers::*;
use crate::ids::ICEBIND_PILLAR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Icebind Pillar: {S}, {T}: Tap target artifact or creature. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ICEBIND_PILLAR, "Icebind Pillar", "{2}{U}")
        .with_supertype(Supertype::Snow)
        .with_ability(
            Ability::activated(
                vec![mana("{S}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Creature]),
                )],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("{S}, {T}: Tap target artifact or creature."),
        )
}
