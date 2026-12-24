use crate::helpers::*;
use crate::ids::SHINESTRIKER;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Shinestriker: Flying
// Vivid — When this creature enters, draw cards equal to the number of colors among permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHINESTRIKER,
        "Shinestriker",
        "{4}{U}{U}",
        &["Elemental"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::DrawCards {
            player: PlayerRef::Controller,
            count: vivid(),
        })
        .with_text("Vivid — When this creature enters, draw cards equal to the number of colors among permanents you control."),
    )
}
