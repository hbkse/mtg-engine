use crate::helpers::*;
use crate::ids::DANCE_OF_THE_TUMBLEWEEDS;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Dance of the Tumbleweeds: Spree (Choose one or more additional costs.)
// + {1} — Search your library for a basic land card or a Desert card, put it onto the battlefield, then shuffle.
// + {3} — Create an X/X green Elemental creature token, where X is the number of lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        DANCE_OF_THE_TUMBLEWEEDS,
        "Dance of the Tumbleweeds",
        "{1}{G}",
    )
    .spree(vec![
        (
            "{1}",
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().any_of(vec![
                    ObjectFilter::basic_land_card_in_library(),
                    ObjectFilter::card_in_library()
                        .with_type(CardType::Land)
                        .subtype("Desert"),
                ]),
                1,
                CardDestination::Battlefield,
            ),
        ),
        (
            "{3}",
            vec![],
            Effect::sized_tokens(
                token("otj", token_ids::ELEMENTAL_X_X_GREEN),
                mtg_engine_core::effect::Amount::Fixed(1),
                count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ),
        ),
    ])
}
