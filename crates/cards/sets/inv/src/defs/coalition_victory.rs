use crate::helpers::*;
use crate::ids::COALITION_VICTORY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Coalition Victory: You win the game if you control a land of each basic land type and a creature of each color.
pub fn card() -> CardDefinition {
    let land_of = |subtype: &str| {
        you_control_one(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .subtype(subtype),
        )
    };
    let creature_of = |color: Color| you_control_one(ObjectFilter::creature().color(color));
    CardDefinition::sorcery(COALITION_VICTORY, "Coalition Victory", "{3}{W}{U}{B}{R}{G}").spell(
        vec![],
        Effect::when(
            Condition::All(vec![
                land_of("Plains"),
                land_of("Island"),
                land_of("Swamp"),
                land_of("Mountain"),
                land_of("Forest"),
                creature_of(Color::White),
                creature_of(Color::Blue),
                creature_of(Color::Black),
                creature_of(Color::Red),
                creature_of(Color::Green),
            ]),
            Effect::win_the_game(),
        ),
    )
}
