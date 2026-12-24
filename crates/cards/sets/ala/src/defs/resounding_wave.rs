use crate::ids::RESOUNDING_WAVE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Resounding Wave: Return target permanent to its owner's hand.
// Cycling {5}{W}{U}{B} ({5}{W}{U}{B}, Discard this card: Draw a card.)
// When you cycle this card, return two target permanents to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RESOUNDING_WAVE, "Resounding Wave", "{2}{U}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_ability(Ability::cycling("{5}{W}{U}{B}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![TargetSpec::object(ObjectFilter::permanent()).exactly(Amount::Fixed(2))],
                Effect::ReturnToHand(Objects::EachTarget),
            )
            .with_text(
                "When you cycle this card, return two target permanents to their owners' hands.",
            ),
        )
}
