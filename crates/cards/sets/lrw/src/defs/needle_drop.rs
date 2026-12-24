use crate::ids::NEEDLE_DROP;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{
    ControllerFilter, EventRole, ObjectFilter, TargetFilter, TargetSpec,
};

// Needle Drop: Needle Drop deals 1 damage to any target that was dealt damage this turn.
// Draw a card.
pub fn card() -> CardDefinition {
    let damaged = || EventFilter::new(EventKind::DamageDealt);
    CardDefinition::instant(NEEDLE_DROP, "Needle Drop", "{R}").spell(
        vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::PlayerWhere {
                who: ControllerFilter::Any,
                condition: Box::new(Condition::Happened {
                    event: damaged().with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                    window: Window::ThisTurn,
                }),
                only_as_chosen: false,
            },
            TargetFilter::Object(
                ObjectFilter::permanent()
                    .any_type(&[CardType::Creature, CardType::Planeswalker, CardType::Battle])
                    .events_this_turn(damaged(), EventRole::Object),
            ),
        ]))],
        Effect::seq(vec![Effect::damage(1, 0), Effect::draw(1)]),
    )
}
