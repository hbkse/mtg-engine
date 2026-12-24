use crate::helpers::*;
use crate::ids::RIVER_OF_TEARS;
use mtg_engine_core::ability::{Cost, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::mana::ManaType;

// River of Tears: {T}: Add {U}. If you played a land this turn, add {B} instead.
pub fn card() -> CardDefinition {
    CardDefinition::land(RIVER_OF_TEARS, "River of Tears").with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::if_else(
            Condition::Happened {
                event: EventFilter::new(EventKind::LandPlayed).by(Who::You),
                window: Window::ThisTurn,
            },
            Effect::add_mana(ManaType::Black),
            Effect::add_mana(ManaType::Blue),
        ),
    ))
}
