use crate::ids::FROZEN_AETHER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Frozen Aether: Artifacts, creatures, and lands your opponents control enter tapped.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FROZEN_AETHER, "Frozen Aether", "{3}{U}").with_ability(
        Ability::Static(StaticAbility::EntersTapped {
            filter: ObjectFilter::permanent()
                .any_type(&[CardType::Artifact, CardType::Creature, CardType::Land])
                .opponent_controls(),
        }),
    )
}
