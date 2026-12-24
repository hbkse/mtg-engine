use crate::ids::SIROCCO;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Sirocco: Target player reveals their hand. For each blue instant card revealed this way, that player discards that card unless they pay 4 life.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0));
    CardDefinition::instant(SIROCCO, "Sirocco", "{1}{R}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::Reveal(Objects::Matching(hand())),
            Effect::ForEachObject {
                what: Objects::Matching(hand().with_type(CardType::Instant).color(Color::Blue)),
                effect: Box::new(Effect::PayOrElse {
                    payer: PlayerRef::Target(0),
                    cost: ResolutionCost::Life {
                        amount: Amount::Fixed(4),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::DiscardObjects(Objects::Affected))),
                }),
            },
        ]),
    )
}
