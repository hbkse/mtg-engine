use crate::ids::MANA_MAZE;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, SharedQuality};

// Mana Maze: Players can't cast spells that share a color with the spell most recently cast this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MANA_MAZE, "Mana Maze", "{1}{U}").with_ability(Ability::Static(
        StaticAbility::CantCast {
            spells: ObjectFilter::spell().shares_with_events(
                SharedQuality::Color,
                EventFilter::cast(Who::Any, ObjectFilter::spell()).latest(),
                Window::ThisTurn,
            ),
            casters: Who::Any,
        },
    ))
}
