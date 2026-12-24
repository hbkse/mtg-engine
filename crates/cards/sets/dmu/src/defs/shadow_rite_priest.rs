use crate::helpers::*;
use crate::ids::SHADOW_RITE_PRIEST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Shadow-Rite Priest: Other Clerics you control get +1/+1.
// {3}{B}{B}, {T}, Sacrifice another Cleric: Search your library for a black creature card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHADOW_RITE_PRIEST,
        "Shadow-Rite Priest",
        "{1}{B}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent().you_control().subtype("Cleric").other(),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            vec![
                mana("{3}{B}{B}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().you_control().subtype("Cleric").other()),
            ],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library()
                    .with_type(mtg_engine_core::card::CardType::Creature)
                    .color(Color::Black),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("{3}{B}{B}, {T}, Sacrifice another Cleric: Search your library for a black creature card, put it onto the battlefield, then shuffle."),
    )
}
