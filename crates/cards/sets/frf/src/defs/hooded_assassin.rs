use crate::helpers::*;
use crate::ids::HOODED_ASSASSIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Hooded Assassin: When this creature enters, choose one —
// • Put a +1/+1 counter on this creature.
// • Destroy target creature that was dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOODED_ASSASSIN,
        "Hooded Assassin",
        "{2}{B}",
        &["Human", "Assassin"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![], plus_one_counter(Objects::This)),
                (
                    vec![TargetSpec::object(ObjectFilter::creature().events_this_turn(
                        EventFilter::new(EventKind::DamageDealt),
                        EventRole::Object,
                    ))],
                    Effect::Destroy(Objects::Target(0)),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Put a +1/+1 counter on this creature.\n• Destroy target creature that was dealt damage this turn."),
    )
}
