use crate::helpers::*;
use crate::ids::TORMENT_OF_HAILFIRE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Torment of Hailfire: Repeat the following process X times. Each opponent loses 3 life unless that player sacrifices a nonland permanent of their choice or discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TORMENT_OF_HAILFIRE, "Torment of Hailfire", "{X}{B}{B}").spell(
        vec![],
        Effect::Repeat {
            times: Amount::X,
            effect: Box::new(Effect::PayOrElse {
                payer: PlayerRef::EachOpponent,
                cost: ResolutionCost::SacrificeOrDiscard {
                    sacrifice: nonland_permanent(),
                    discard: ObjectFilter::card_in_hand(),
                },
                then: None,
                otherwise: Some(Box::new(lose(3, PlayerRef::EachOpponent))),
            }),
        },
    )
}
