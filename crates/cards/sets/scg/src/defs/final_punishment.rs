use crate::ids::FINAL_PUNISHMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::TargetSpec;

// Final Punishment: Target player loses life equal to the damage already dealt to that player this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FINAL_PUNISHMENT, "Final Punishment", "{3}{B}{B}").spell(
        vec![TargetSpec::player()],
        // Rule 120.3a: damage dealt to a player; summed over this turn.
        Effect::LoseLife {
            player: PlayerRef::Target(0),
            amount: Amount::SumEvents {
                event: EventFilter::new(EventKind::DamageDealt)
                    .with(EventPredicate::PlayerIs(PlayerRef::Target(0))),
                window: Window::ThisTurn,
            },
        },
    )
}
