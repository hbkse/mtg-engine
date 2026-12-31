use crate::helpers::*;
use crate::ids::TRANSPOSE;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};

// Transpose: Draw a card, then discard a card. You lose 1 life. If this spell was cast from your hand, create a 0/1 black Wizard creature token with "Whenever you cast a noncreature spell, this token deals 1 damage to each opponent."
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRANSPOSE, "Transpose", "{2}{B}")
        .with_keywords(&[Keyword::Rebound])
        .spell(
            vec![],
            Effect::seq(vec![
                draw_then_discard(1, 1),
                lose(1, PlayerRef::Controller),
                Effect::when(
                    Condition::CastFromHand,
                    Effect::create_tokens(token("fic", token_ids::WIZARD_0_1_BLACK), 1),
                ),
            ]),
        )
}
