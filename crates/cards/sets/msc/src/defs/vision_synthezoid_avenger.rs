use crate::ids::VISION_SYNTHEZOID_AVENGER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Vision, Synthezoid Avenger: Flying
// Whenever a player casts a spell, if it isn't that player's turn, choose one —
// • Put a +1/+1 counter on Vision.
// • Vision phases out. (Treat him and anything attached to him as though they don't exist until your next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VISION_SYNTHEZOID_AVENGER,
        "Vision, Synthezoid Avenger",
        "{4}",
        &["Robot", "Hero"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered_modal(
            Trigger::casts(Who::Any, ObjectFilter::spell()),
            Some(Condition::Not(Box::new(Condition::SamePlayer(
                PlayerRef::Triggering,
                PlayerRef::ActivePlayer,
            )))),
            vec![
                (vec![], Effect::plus_one_counters_on_self(1)),
                (vec![], Effect::phase_out(Objects::This)),
            ],
            false,
        )
        .with_text("Whenever a player casts a spell, if it isn't that player's turn, choose one —\n• Put a +1/+1 counter on Vision.\n• Vision phases out."),
    )
}
