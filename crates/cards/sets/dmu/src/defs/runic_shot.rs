use crate::ids::RUNIC_SHOT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Runic Shot: Kicker {U} (You may pay an additional {U} as you cast this spell.)
// Destroy target tapped creature. If this spell was kicked, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RUNIC_SHOT, "Runic Shot", "{W}")
        .with_ability(Ability::kicker("{U}"))
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::when(Condition::Kicked, Effect::scry(2)),
            ]),
        )
}
