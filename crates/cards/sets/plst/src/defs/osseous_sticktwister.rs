use crate::helpers::*;
use crate::ids::OSSEOUS_STICKTWISTER;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, DamageTo, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::ObjectFilter;

// Osseous Sticktwister: Lifelink
// Delirium — At the beginning of your end step, if there are four or more card types among cards in your graveyard, each opponent may sacrifice a nonland permanent of their choice or discard a card. Then this creature deals damage equal to its power to each opponent who didn't sacrifice a permanent or discard a card this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OSSEOUS_STICKTWISTER,
        "Osseous Sticktwister",
        "{1}{B}",
        &["Scarecrow"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            delirium(),
            vec![],
            // With two players "Then" is the same as each opponent's own
            // choice followed by their damage.
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::PayOrElse {
                    payer: PlayerRef::ThatPlayer,
                    cost: ResolutionCost::SacrificeOrDiscard {
                        sacrifice: nonland_permanent(),
                        discard: ObjectFilter::card_in_hand(),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::ThatPlayer),
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        },
                    })),
                }),
            },
        )
        .with_text("Delirium — At the beginning of your end step, if there are four or more card types among cards in your graveyard, each opponent may sacrifice a nonland permanent of their choice or discard a card. Then this creature deals damage equal to its power to each opponent who didn't sacrifice a permanent or discard a card this way."),
    )
}
