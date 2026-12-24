use crate::ids::OPPORTUNIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Opportunist: {T}: This creature deals 1 damage to target creature that was dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OPPORTUNIST,
        "Opportunist",
        "{2}{R}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .events_this_turn(EventFilter::new(EventKind::DamageDealt), EventRole::Object),
            )],
            Effect::damage(1, 0),
        )
        .with_text(
            "{T}: This creature deals 1 damage to target creature that was dealt damage this turn.",
        ),
    )
}
