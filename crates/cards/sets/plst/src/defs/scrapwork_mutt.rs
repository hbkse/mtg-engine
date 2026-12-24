use crate::ids::SCRAPWORK_MUTT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Scrapwork Mutt: When this creature enters, you may discard a card. If you do, draw a card.
// Unearth {1}{R} ({1}{R}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCRAPWORK_MUTT, "Scrapwork Mutt", "{2}", &["Dog"], 2, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            })
            .with_text(
                "When this creature enters, you may discard a card. If you do, draw a card.",
            ),
        )
        .with_ability(Ability::unearth("{1}{R}"))
}
