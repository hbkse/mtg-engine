use crate::ids::FIRE_AND_BRIMSTONE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::TargetSpec;

// Fire and Brimstone: Fire and Brimstone deals 4 damage to target player who attacked this turn and 4 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIRE_AND_BRIMSTONE, "Fire and Brimstone", "{3}{W}{W}").spell(
        vec![TargetSpec::player_who(Condition::Happened {
            event: EventFilter::new(EventKind::Attacked)
                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
            window: Window::ThisTurn,
        })],
        Effect::damage_at_once(
            Objects::This,
            vec![
                (DamageTo::Target(0), Amount::Fixed(4)),
                (DamageTo::Players(PlayerRef::Controller), Amount::Fixed(4)),
            ],
        ),
    )
}
