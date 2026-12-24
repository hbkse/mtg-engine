use crate::ids::HELICARRIER_STRIKE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Helicarrier Strike: Teamwork 2 (As an additional cost to cast this spell, you may tap any number of creatures you control with total power 2 or more.)
// Helicarrier Strike deals 2 damage to target attacking or blocking creature. If this spell was cast using teamwork, it deals 4 damage to that creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HELICARRIER_STRIKE, "Helicarrier Strike", "{W}")
        .with_ability(Ability::teamwork(2))
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::If {
                condition: Condition::CastUsingTeamwork,
                then: Box::new(Effect::damage(4, 0)),
                otherwise: Some(Box::new(Effect::damage(2, 0))),
            },
        )
}
