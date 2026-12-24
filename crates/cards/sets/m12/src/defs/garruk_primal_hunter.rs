use crate::helpers::*;
use crate::ids::GARRUK_PRIMAL_HUNTER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Garruk, Primal Hunter: +1: Create a 3/3 green Beast creature token.
// −3: Draw cards equal to the greatest power among creatures you control.
// −6: Create a 6/6 green Wurm creature token for each land you control.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        GARRUK_PRIMAL_HUNTER,
        "Garruk, Primal Hunter",
        "{2}{G}{G}{G}",
        "Garruk",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::create_tokens(token("m12", token_ids::BEAST_3_3_GREEN), 1),
        )
        .with_text("+1: Create a 3/3 green Beast creature token."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control()),
                    what: Aggregate::GreatestPower,
                },
            },
        )
        .with_text("−3: Draw cards equal to the greatest power among creatures you control."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("m12", token_ids::WURM_6_6_GREEN)),
                count: count(ObjectFilter::permanent().with_type(Land).you_control()),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("−6: Create a 6/6 green Wurm creature token for each land you control."),
    )
}
