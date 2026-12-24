use crate::ids::QUTRUB_FORAYER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Qutrub Forayer: When this creature enters, choose one —
// • Destroy target creature that was dealt damage this turn.
// • Exile up to two target cards from a single graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUTRUB_FORAYER,
        "Qutrub Forayer",
        "{2}{B}",
        &["Zombie", "Horror"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    // "Was dealt damage": the creature is the damage's object.
                    vec![TargetSpec::object(ObjectFilter::creature().events_this_turn(
                        EventFilter::new(EventKind::DamageDealt),
                        EventRole::Object,
                    ))],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![
                        TargetSpec::object(ObjectFilter::card_in_graveyard()).optional(),
                        TargetSpec::object(ObjectFilter::card_in_graveyard())
                            .optional()
                            .same_zone_as(0),
                    ],
                    Effect::seq(vec![
                        Effect::exile(Objects::Target(0)),
                        Effect::exile(Objects::Target(1)),
                    ]),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Destroy target creature that was dealt damage this turn.\n• Exile up to two target cards from a single graveyard."),
    )
}
