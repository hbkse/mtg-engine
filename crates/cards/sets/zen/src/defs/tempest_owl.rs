use crate::ids::TEMPEST_OWL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tempest Owl: Kicker {4}{U} (You may pay an additional {4}{U} as you cast this spell.)
// Flying
// When this creature enters, if it was kicked, tap up to three target permanents.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TEMPEST_OWL, "Tempest Owl", "{1}{U}", &["Bird"], 1, 2)
        .with_ability(Ability::kicker("{4}{U}"))
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::Kicked,
                vec![TargetSpec::object(ObjectFilter::permanent()).up_to(Amount::Fixed(3))],
                Effect::Tap(Objects::EachTarget),
            )
            .with_text(
                "When this creature enters, if it was kicked, tap up to three target permanents.",
            ),
        )
}
