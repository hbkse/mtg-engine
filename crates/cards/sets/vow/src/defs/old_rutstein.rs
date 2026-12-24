use crate::helpers::*;
use crate::ids::OLD_RUTSTEIN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Old Rutstein: When Old Rutstein enters and at the beginning of your upkeep, mill a card. If a land card is milled this way, create a Treasure token. If a creature card is milled this way, create a 1/1 green Insect creature token. If a noncreature, nonland card is milled this way, create a Blood token.
pub fn card() -> CardDefinition {
    // Rules 701.17c-d: any of the cards milled, wherever they went. Tracked,
    // since each token made is the last object moved.
    let milled = || ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("milled"));
    CardDefinition::creature(
        OLD_RUTSTEIN,
        "Old Rutstein",
        "{1}{B}{G}",
        &["Human", "Peasant"],
        1,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::your_upkeep()]),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                }.named("milled"),
                Effect::when(
                    one_exists(milled().with_type(CardType::Land)),
                    Effect::create_tokens(token("vow", token_ids::TREASURE), 1),
                ),
                Effect::when(
                    one_exists(milled().with_type(CardType::Creature)),
                    Effect::create_tokens(token("vow", token_ids::INSECT_1_1_GREEN), 1),
                ),
                Effect::when(
                    one_exists(
                        milled()
                            .not_type(CardType::Creature)
                            .not_type(CardType::Land),
                    ),
                    Effect::create_tokens(token("vow", token_ids::BLOOD), 1),
                ),
            ]),
        )
        .with_text("When Old Rutstein enters and at the beginning of your upkeep, mill a card. If a land card is milled this way, create a Treasure token. If a creature card is milled this way, create a 1/1 green Insect creature token. If a noncreature, nonland card is milled this way, create a Blood token."),
    )
}
