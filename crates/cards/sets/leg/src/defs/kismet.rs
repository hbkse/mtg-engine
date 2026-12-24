use crate::ids::KISMET;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::target::ObjectFilter;

// Kismet: Artifacts, creatures, and lands your opponents control enter tapped.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(KISMET, "Kismet", "{3}{W}")
        // Rule 614.1c: a replacement effect on how they enter.
        .with_ability(Ability::Static(StaticAbility::EntersTapped {
            filter: ObjectFilter::permanent()
                .any_type(&[Artifact, Creature, Land])
                .opponent_controls(),
        }))
}
