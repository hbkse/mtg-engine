use crate::ids::THIRST_FOR_DISCOVERY;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Thirst for Discovery: Draw three cards. Then discard two cards unless you discard a basic land card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THIRST_FOR_DISCOVERY, "Thirst for Discovery", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(3),
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::DiscardMatching {
                    filter: ObjectFilter::card_in_hand()
                        .supertype(Supertype::Basic)
                        .with_type(CardType::Land),
                },
                then: None,
                otherwise: Some(Box::new(Effect::Discard {
                    player: PlayerRef::Controller,
                    count: Some(Amount::Fixed(2)),
                })),
            },
        ]),
    )
}
