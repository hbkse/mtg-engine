use crate::helpers::*;
use crate::ids::RIVER_HOOPOE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// River Hoopoe: Flying
// {3}{G}{U}: You gain 2 life and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RIVER_HOOPOE, "River Hoopoe", "{G}{U}", &["Bird"], 1, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{3}{G}{U}")],
                vec![],
                Effect::seq(vec![Effect::gain_life(2), Effect::draw(1)]),
            )
            .with_text("{3}{G}{U}: You gain 2 life and draw a card."),
        )
}
