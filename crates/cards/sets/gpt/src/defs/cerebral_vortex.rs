use crate::ids::CEREBRAL_VORTEX;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::TargetSpec;

// Cerebral Vortex: Target player draws two cards, then Cerebral Vortex deals damage to that player equal to the number of cards they've drawn this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CEREBRAL_VORTEX, "Cerebral Vortex", "{1}{U}{R}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Target(0)),
                // The target's draws, not the caster's.
                amount: Amount::count_this_turn(
                    EventFilter::new(EventKind::Drew)
                        .with(EventPredicate::PlayerIs(PlayerRef::Target(0))),
                ),
            },
        ]),
    )
}
