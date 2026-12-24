use crate::helpers::*;
use crate::ids::THERE_AND_BACK_AGAIN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// There and Back Again: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Up to one target creature can't block for as long as you control this Saga. The Ring tempts you.
// II — Search your library for a Mountain card, put it onto the battlefield, then shuffle.
// III — Create Smaug, a legendary 6/6 red Dragon creature token with flying, haste, and "When Smaug dies, create fourteen Treasure tokens."
pub fn card() -> CardDefinition {
    CardDefinition::saga(THERE_AND_BACK_AGAIN, "There and Back Again", "{3}{R}{R}")
    .with_ability(
        Ability::chapter(
            &[1],
            vec![TargetSpec::creature().optional()],
            Effect::seq(vec![
                // Rule 611.2b: while you control this Saga.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::YouControlSource,
                    effect: Box::new(Effect::restrict(
                        Objects::Target(0),
                        Restriction::CantBlock,
                    )),
                },
                Effect::ring_tempts_you(),
            ]),
        )
        .with_text("I — Up to one target creature can't block for as long as you control this Saga. The Ring tempts you."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().subtype("Mountain"),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("II — Search your library for a Mountain card, put it onto the battlefield, then shuffle."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![],
            Effect::create_tokens(token("ltr", token_ids::SMAUG), 1),
        )
        .with_text("III — Create Smaug, a legendary 6/6 red Dragon creature token with flying, haste, and \"When Smaug dies, create fourteen Treasure tokens.\""),
    )
}
