use crate::helpers::*;
use crate::ids::DOWNWIND_AMBUSHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, TargetSpec};

// Downwind Ambusher: Flash
// When this creature enters, choose one —
// • Target creature an opponent controls gets -1/-1 until end of turn.
// • Destroy target creature an opponent controls that was dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOWNWIND_AMBUSHER,
        "Downwind Ambusher",
        "{3}{B}",
        &["Skunk", "Assassin"],
        4,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(opponents_creature())],
                    Effect::pump(0, -1, -1),
                ),
                (
                    // Rule 700.1: "was dealt damage this turn" is a damage
                    // event with the creature as its object.
                    vec![TargetSpec::object(opponents_creature().events_this_turn(
                        EventFilter::new(EventKind::DamageDealt),
                        EventRole::Object,
                    ))],
                    Effect::Destroy(Objects::Target(0)),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Target creature an opponent controls gets -1/-1 until end of turn.\n• Destroy target creature an opponent controls that was dealt damage this turn."),
    )
}
