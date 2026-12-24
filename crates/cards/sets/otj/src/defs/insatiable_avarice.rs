use crate::helpers::*;
use crate::ids::INSATIABLE_AVARICE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Insatiable Avarice: Spree (Choose one or more additional costs.)
// + {2} — Search your library for a card, then shuffle and put that card on top.
// + {B}{B} — Target player draws three cards and loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INSATIABLE_AVARICE, "Insatiable Avarice", "{B}").spree(vec![
        (
            "{2}",
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library(),
                1,
                CardDestination::TopOfLibrary,
            ),
        ),
        (
            "{B}{B}",
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(3),
                },
                lose(3, PlayerRef::Target(0)),
            ]),
        ),
    ])
}
