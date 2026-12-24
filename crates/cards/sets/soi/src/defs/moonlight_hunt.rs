use crate::helpers::*;
use crate::ids::MOONLIGHT_HUNT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{Predicate, TargetSpec};

// Moonlight Hunt: Choose target creature you don't control. Each creature you control that's a Wolf or a Werewolf deals damage equal to its power to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MOONLIGHT_HUNT, "Moonlight Hunt", "{1}{G}").spell(
        vec![TargetSpec::object(opponents_creature())],
        // Rule 120.4a: they deal their damage at the same time.
        Effect::DealDamage {
            from: Objects::Matching(
                creatures_you_control()
                    .with(Predicate::Subtype(vec!["Wolf".into(), "Werewolf".into()])),
            ),
            to: DamageTo::Target(0),
            amount: Amount::Quantity {
                of: Objects::DamageSource,
                what: Quantity::Power,
            },
        },
    )
}
