use crate::helpers::*;
use crate::ids::SOUL_OF_RAVNICA;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Soul of Ravnica: Flying
// {5}{U}{U}: Draw a card for each color among permanents you control.
// {5}{U}{U}, Exile this card from your graveyard: Draw a card for each color among permanents you control.
pub fn card() -> CardDefinition {
    // Rule 105.1: the colors among them.
    let draw = || Effect::DrawCards {
        player: PlayerRef::Controller,
        count: Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::permanent().you_control()),
            what: Aggregate::DistinctColors,
        },
    };
    CardDefinition::creature(
        SOUL_OF_RAVNICA,
        "Soul of Ravnica",
        "{4}{U}{U}",
        &["Avatar"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(vec![mana("{5}{U}{U}")], vec![], draw())
            .with_text("{5}{U}{U}: Draw a card for each color among permanents you control."),
    )
    .with_ability(
        from_graveyard(vec![mana("{5}{U}{U}"), Cost::ExileThis], vec![], draw(), false)
            .with_text("{5}{U}{U}, Exile this card from your graveyard: Draw a card for each color among permanents you control."),
    )
}
