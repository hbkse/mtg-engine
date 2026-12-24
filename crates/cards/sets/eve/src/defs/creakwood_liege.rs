use crate::helpers::*;
use crate::ids::CREAKWOOD_LIEGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Creakwood Liege: Other black creatures you control get +1/+1.
// Other green creatures you control get +1/+1.
// At the beginning of your upkeep, you may create a 1/1 black and green Worm creature token.
pub fn card() -> CardDefinition {
    let other_creatures = || ObjectFilter::creature().you_control().other();
    CardDefinition::creature(
        CREAKWOOD_LIEGE,
        "Creakwood Liege",
        "{1}{B/G}{B/G}{B/G}",
        &["Horror"],
        2,
        2,
    )
    .with_ability(Ability::anthem(other_creatures().color(Color::Black), 1, 1))
    .with_ability(Ability::anthem(other_creatures().color(Color::Green), 1, 1))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::create_tokens(
                    token("eve", token_ids::WORM_1_1_BLACK_GREEN),
                    1,
                )),
            },
        )
        .with_text("At the beginning of your upkeep, you may create a 1/1 black and green Worm creature token."),
    )
}
