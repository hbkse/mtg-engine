use crate::ids::SIMULACRUM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::TargetSpec;

// Simulacrum: You gain life equal to the damage dealt to you this turn. Simulacrum deals damage to target creature you control equal to the damage dealt to you this turn.
pub fn card() -> CardDefinition {
    // Rule 120.3a: damage dealt to you, summed over this turn.
    let damage_to_you = || Amount::SumEvents {
        event: EventFilter::new(EventKind::DamageDealt)
            .with(EventPredicate::PlayerIs(PlayerRef::Controller)),
        window: Window::ThisTurn,
    };
    CardDefinition::instant(SIMULACRUM, "Simulacrum", "{1}{B}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: damage_to_you(),
            },
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: damage_to_you(),
            },
        ]),
    )
}
