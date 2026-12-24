use crate::ids::SUSPICIOUS_DETONATION;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Suspicious Detonation: This spell costs {3} less to cast if you've sacrificed an artifact this turn.
// This spell can't be countered. (This includes by the ward ability.)
// Suspicious Detonation deals 4 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SUSPICIOUS_DETONATION, "Suspicious Detonation", "{4}{R}")
        .with_ability(Ability::CostsLess {
            amount: 3,
            per: None,
            condition: Some(Condition::happened_this_turn(
                EventFilter::new(EventKind::Sacrificed)
                    .by(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any).with_type(Artifact)),
            )),
        })
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(vec![TargetSpec::creature()], Effect::damage(4, 0))
}
