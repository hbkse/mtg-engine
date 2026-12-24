use crate::helpers::*;
use crate::ids::PACK_GUARDIAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Pack Guardian: Flash
// When this creature enters, you may discard a land card. If you do, create a 2/2 green Wolf creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PACK_GUARDIAN,
        "Pack Guardian",
        "{2}{G}{G}",
        &["Wolf", "Spirit"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::DiscardMatching {
                filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
            },
            then: Some(Box::new(Effect::create_tokens(
                token("soi", token_ids::WOLF_2_2_GREEN),
                1,
            ))),
            otherwise: None,
        })
        .with_text("When this creature enters, you may discard a land card. If you do, create a 2/2 green Wolf creature token."),
    )
}
