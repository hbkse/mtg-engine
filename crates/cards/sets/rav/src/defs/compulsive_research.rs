use crate::ids::COMPULSIVE_RESEARCH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Compulsive Research: Target player draws three cards. Then that player discards two cards unless they discard a land card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COMPULSIVE_RESEARCH, "Compulsive Research", "{2}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(3),
            },
            Effect::PayOrElse {
                payer: PlayerRef::Target(0),
                cost: ResolutionCost::DiscardMatching {
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                },
                then: None,
                otherwise: Some(Box::new(Effect::Discard {
                    player: PlayerRef::Target(0),
                    count: Some(Amount::Fixed(2)),
                })),
            },
        ]),
    )
}
