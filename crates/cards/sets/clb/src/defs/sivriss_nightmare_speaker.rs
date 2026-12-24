use crate::ids::SIVRISS_NIGHTMARE_SPEAKER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sivriss, Nightmare Speaker: {T}, Sacrifice another creature or an artifact: For each opponent, you mill a card, then return that card from your graveyard to your hand unless that player pays 3 life. (To mill a card, put the top card of your library into your graveyard.)
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
    SIVRISS_NIGHTMARE_SPEAKER,
    "Sivriss, Nightmare Speaker",
    "{3}{B}",
    &["Snake", "Cleric", "Warlock"],
    3,
    3,
)
.legendary()
.with_keywords(&[Keyword::ChooseABackground])
.with_ability(
    Ability::activated(
        vec![
            Cost::Tap,
            Cost::SacrificeMatching(ObjectFilter::permanent().you_control().any_of(vec![
                any().with_type(CardType::Creature).other(),
                any().with_type(CardType::Artifact),
            ])),
        ],
        vec![],
        Effect::ForEachPlayer {
            players: PlayerRef::EachOpponent,
            effect: Box::new(Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                }
                .named("milled"),
                Effect::PayOrElse {
                    payer: PlayerRef::ThatPlayer,
                    cost: ResolutionCost::Life {
                        amount: Amount::Fixed(3),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::ReturnToHand(Objects::Matching(
                        ObjectFilter::card_in_graveyard().among(Objects::named("milled")),
                    )))),
                },
            ])),
        },
    )
    .with_text("{T}, Sacrifice another creature or an artifact: For each opponent, you mill a card, then return that card from your graveyard to your hand unless that player pays 3 life."),
)
}
