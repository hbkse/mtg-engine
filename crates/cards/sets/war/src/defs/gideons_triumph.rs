use crate::helpers::*;
use crate::ids::GIDEONS_TRIUMPH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Gideon's Triumph: Target opponent sacrifices a creature of their choice that attacked or blocked this turn. If you control a Gideon planeswalker, that player sacrifices two of those creatures of their choice instead.
pub fn card() -> CardDefinition {
    let fought = || {
        ObjectFilter::creature().any_of(vec![
            ObjectFilter::creature().attacked_this_turn(),
            ObjectFilter::creature()
                .events_this_turn(EventFilter::new(EventKind::Blocks), EventRole::Object),
        ])
    };
    let sacrifice = |n: i32| Effect::PlayerSacrifices {
        player: PlayerRef::Target(0),
        filter: fought(),
        count: Amount::Fixed(n),
    };
    CardDefinition::instant(GIDEONS_TRIUMPH, "Gideon's Triumph", "{1}{W}").spell(
        vec![TargetSpec::opponent()],
        Effect::if_else(
            control_at_least(
                ObjectFilter::permanent()
                    .with_type(CardType::Planeswalker)
                    .subtype("Gideon"),
                1,
            ),
            sacrifice(2),
            sacrifice(1),
        ),
    )
}
