use crate::helpers::*;
use crate::ids::THE_BIRTH_OF_MELETIS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// The Birth of Meletis: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Search your library for a basic Plains card, reveal it, put it into your hand, then shuffle.
// II — Create a 0/4 colorless Wall artifact creature token with defender.
// III — You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_BIRTH_OF_MELETIS, "The Birth of Meletis", "{1}{W}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .supertype(mtg_engine_core::card::Supertype::Basic)
                        .subtype("Plains"),
                    1,
                    CardDestination::Hand,
                ),
            )
            .with_text("I — Search your library for a basic Plains card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::create_tokens(
                    token("thb", token_ids::WALL_0_4_COLORLESS_ARTIFACT_DEFENDER),
                    1,
                ),
            )
            .with_text("II — Create a 0/4 colorless Wall artifact creature token with defender."),
        )
        .with_ability(
            Ability::chapter(&[3], vec![], Effect::gain_life(2)).with_text("III — You gain 2 life."),
        )
}
