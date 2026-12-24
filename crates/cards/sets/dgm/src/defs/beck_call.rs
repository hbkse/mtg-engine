use crate::helpers::*;
use crate::ids::BECK_CALL;
use crate::token_ids;
use mtg_engine_core::ability::{Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Beck // Call
// Beck ({G}{U}, Sorcery): Whenever a creature enters this turn, you may draw a card.
// Call ({4}{W}{U}, Sorcery): Create four 1/1 white Bird creature tokens with flying.
// Fuse (You may cast one or both halves of this card from your hand.)
pub fn card() -> CardDefinition {
    let id = BECK_CALL;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Beck", "{G}{U}").spell(
            vec![],
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::enters(ObjectFilter::creature()))),
                Effect::Optional {
                    effect: Box::new(Effect::draw(1)),
                },
            ),
        ),
        CardDefinition::sorcery(id, "Call", "{4}{W}{U}")
            .spell(
                vec![],
                Effect::create_tokens(token("dgm", token_ids::BIRD_1_1_WHITE), 4),
            )
            .with_keywords(&[Keyword::Fuse]),
    )
}
