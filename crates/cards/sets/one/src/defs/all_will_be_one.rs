use crate::ids::ALL_WILL_BE_ONE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// All Will Be One: Whenever you put one or more counters on a permanent or player, this enchantment deals that much damage to target opponent, creature an opponent controls, or planeswalker an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ALL_WILL_BE_ONE, "All Will Be One", "{3}{R}{R}").with_ability(
        Ability::triggered(
            // Rule 603.2c: once for each permanent or player, "that much"
            // being all the counters put on it at once.
            Trigger::OneOrMoreOnEach(EventFilter::new(EventKind::CountersPut).by(Who::You)),
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Player(ControllerFilter::Opponent),
                TargetFilter::Object(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Creature, CardType::Planeswalker])
                        .opponent_controls(),
                ),
            ]))],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever you put one or more counters on a permanent or player, this enchantment deals that much damage to target opponent, creature an opponent controls, or planeswalker an opponent controls."),
    )
}
