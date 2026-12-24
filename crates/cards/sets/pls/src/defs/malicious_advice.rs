use crate::ids::MALICIOUS_ADVICE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Malicious Advice: Tap X target artifacts, creatures, and/or lands. You lose X life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MALICIOUS_ADVICE, "Malicious Advice", "{X}{U}{B}").spell(
        // Rule 601.2c: exactly X targets.
        vec![
            TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .with_type(CardType::Creature)
                    .with_type(CardType::Land),
            )
            .exactly(Amount::X),
        ],
        Effect::seq(vec![
            Effect::Tap(Objects::EachTarget),
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        ]),
    )
}
