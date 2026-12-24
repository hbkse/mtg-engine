use crate::ids::VENGEFUL_TRACKER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Vengeful Tracker: Whenever an opponent sacrifices an artifact, this creature deals 2 damage to them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENGEFUL_TRACKER,
        "Vengeful Tracker",
        "{1}{R}",
        &["Human", "Detective"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Sacrificed)
                    .by(Who::Opponent)
                    .object(ObjectFilter::in_zone(FilterZone::Any).with_type(Artifact)),
            ),
            vec![],
            // Its controller as it last existed is the player who
            // sacrificed it.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::Fixed(2),
            },
        )
        .with_text(
            "Whenever an opponent sacrifices an artifact, this creature deals 2 damage to them.",
        ),
    )
}
