use crate::ids::SHATTERED_CRYPT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shattered Crypt: Return X target creature cards from your graveyard to your hand. You lose X life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHATTERED_CRYPT, "Shattered Crypt", "{X}{B}{B}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature),
            )
            .exactly(Amount::X),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::EachTarget),
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        ]),
    )
}
