use crate::ids::JILT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Jilt: Kicker {1}{R} (You may pay an additional {1}{R} as you cast this spell.)
// Return target creature to its owner's hand. If this spell was kicked, it deals 2 damage to another target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JILT, "Jilt", "{1}{U}")
        .with_ability(Ability::kicker("{1}{R}"))
        .spell(
            vec![
                TargetSpec::creature(),
                TargetSpec::creature().different_from_target(0).if_kicked(),
            ],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::when(Condition::Kicked, Effect::damage(2, 1)),
            ]),
        )
}
