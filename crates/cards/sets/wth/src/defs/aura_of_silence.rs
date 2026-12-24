use crate::helpers::*;
use crate::ids::AURA_OF_SILENCE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aura of Silence: Artifact and enchantment spells your opponents cast cost {2} more to cast.
// Sacrifice this enchantment: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AURA_OF_SILENCE, "Aura of Silence", "{1}{W}{W}")
        .with_ability(Ability::Static(StaticAbility::CostIncrease {
            spells: ObjectFilter::spell()
                .any_type(&[Artifact, Enchantment])
                .opponent_controls(),
            amount: 2,
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::object(artifact_or_enchantment())],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("Sacrifice this enchantment: Destroy target artifact or enchantment."),
        )
}
