use crate::helpers::*;
use crate::ids::SEVEN_OF_NINE_TERTIARY_ADJUNCT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Seven of Nine, Tertiary Adjunct: That Is Irrelevant — {T}: Draw a card, then discard a card. When you discard a nonland card this way, put two charge counters on up to one target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEVEN_OF_NINE_TERTIARY_ADJUNCT,
        "Seven of Nine, Tertiary Adjunct",
        "{2}{U}",
        &["Borg"],
        1,
        4,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                discard(1).named("discarded"),
                // Rule 603.12: a reflexive trigger for a nonland card discarded this way.
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("discarded"),
                        filter: ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(artifact()).optional()],
                        effect: Box::new(put_counters(Objects::Target(0), named("charge"), 2)),
                    },
                ),
            ]),
        )
        .with_text("That Is Irrelevant — {T}: Draw a card, then discard a card. When you discard a nonland card this way, put two charge counters on up to one target artifact."),
    )
}
