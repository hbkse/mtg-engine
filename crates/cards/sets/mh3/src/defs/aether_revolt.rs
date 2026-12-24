use crate::helpers::*;
use crate::ids::AETHER_REVOLT;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Aether Revolt: Revolt — As long as a permanent left the battlefield under your control this turn, if a source you control would deal noncombat damage to an opponent or a permanent an opponent controls, it deals that much damage plus 2 instead.
// Whenever you get one or more {E} (energy counters), this enchantment deals that much damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AETHER_REVOLT, "Aether Revolt", "{2}{R}{R}")
        .with_ability(Ability::as_long_as(
            revolt(),
            StaticAbility::Replace {
                event: ProposedEvent::DamageDealt {
                    source: ObjectFilter::in_zone(FilterZone::Any).you_control(),
                    opponents_only: true,
                    to_player: None,
                    combat: Some(false),
                    to: None,
                },
                instead: Instead::Plus(Amount::Fixed(2)),
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::gets_counters(Who::You, CounterKind::energy()),
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::EventAmount,
                },
            )
            .with_text("Whenever you get one or more {E} (energy counters), this enchantment deals that much damage to any target."),
        )
}
