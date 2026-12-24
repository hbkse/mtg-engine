use crate::helpers::*;
use crate::ids::CUTTHROAT_NEGOTIATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Cutthroat Negotiator: Parley — Whenever this creature attacks, each player reveals the top card of their library. For each nonland card revealed this way, you create a tapped Treasure token. Then each player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CUTTHROAT_NEGOTIATOR,
        "Cutthroat Negotiator",
        "{2}{U}{R}",
        &["Orc", "Pirate"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::EachPlayer,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("revealed"),
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("mom", token_ids::TREASURE),
                    count(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .not_type(CardType::Land)
                            .among(Objects::named("revealed")),
                    ),
                )
                .tokens_tapped(),
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("Parley — Whenever this creature attacks, each player reveals the top card of their library. For each nonland card revealed this way, you create a tapped Treasure token. Then each player draws a card."),
    )
}
