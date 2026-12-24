use crate::ids::PRACTICAL_RESEARCH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Practical Research: Draw four cards. Then discard two cards unless you discard an instant or sorcery card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PRACTICAL_RESEARCH, "Practical Research", "{3}{U}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(4),
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::DiscardMatching {
                    filter: ObjectFilter::card_in_hand()
                        .any_type(&[CardType::Instant, CardType::Sorcery]),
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
