use crate::helpers::*;
use crate::ids::DEMORALIZE;
use mtg_engine_core::ability::{Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Demoralize: All creatures gain menace until end of turn. (They can't be blocked except by two or more creatures.)
// Threshold — If there are seven or more cards in your graveyard, creatures can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEMORALIZE, "Demoralize", "{2}{R}")
        // Rule 611.2c: menace is gained by the creatures there now; "creatures
        // can't block" holds for every creature this turn.
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Matching(ObjectFilter::creature()), Keyword::Menace),
                Effect::when(
                    threshold(),
                    Effect::this_turn_only(StaticAbility::Restriction {
                        filter: ObjectFilter::creature(),
                        restriction: Restriction::CantBlock,
                    }),
                ),
            ]),
        )
}
