use crate::ids::SOUL_STRINGS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soul Strings: Return two target creature cards from your graveyard to your hand unless any player pays {X}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SOUL_STRINGS, "Soul Strings", "{X}{B}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature),
            )
            .exactly(Amount::Fixed(2)),
        ],
        Effect::AnyPlayerMayPay {
            cost: ResolutionCost::ManaAmount { amount: Amount::X },
            then: None,
            otherwise: Some(Box::new(Effect::ReturnToHand(Objects::EachTarget))),
        },
    )
}
