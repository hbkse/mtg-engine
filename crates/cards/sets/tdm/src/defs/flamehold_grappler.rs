use crate::ids::FLAMEHOLD_GRAPPLER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Flamehold Grappler: First strike
// When this creature enters, copy the next spell you cast this turn when you cast it. You may choose new targets for the copy. (A copy of a permanent spell becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAMEHOLD_GRAPPLER,
        "Flamehold Grappler",
        "{U}{R}{W}",
        &["Human", "Monk"],
        3,
        3,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::when_enters(
            // Rule 603.7a: a delayed triggered ability; 707.10c: the copy
            // may get new targets.
            Effect::delayed(
                DelayedAt::YouNextCast(ObjectFilter::spell()),
                Effect::copy_spell(Objects::Triggering),
            )
            .this_turn(),
        )
        .with_text("When this creature enters, copy the next spell you cast this turn when you cast it. You may choose new targets for the copy."),
    )
}
