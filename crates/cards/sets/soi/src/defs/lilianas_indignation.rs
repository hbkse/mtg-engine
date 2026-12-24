use crate::helpers::*;
use crate::ids::LILIANAS_INDIGNATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Liliana's Indignation: Mill X cards. Target player loses 2 life for each creature card put into your graveyard this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LILIANAS_INDIGNATION, "Liliana's Indignation", "{X}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::X,
            }
            .named("milled"),
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Scaled(
                    Box::new(count(
                        ObjectFilter::card_in_graveyard()
                            .among(Objects::named("milled"))
                            .with_type(CardType::Creature),
                    )),
                    2,
                ),
            },
        ]),
    )
}
