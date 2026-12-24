use crate::helpers::*;
use crate::ids::ENSLAVED_SCOUT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Enslaved Scout: {2}: This creature gains mountainwalk until end of turn. (It can't be blocked as long as defending player controls a Mountain.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENSLAVED_SCOUT,
        "Enslaved Scout",
        "{2}{R}",
        &["Goblin", "Scout"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::gain_ability(Objects::This, Ability::landwalk_of_type("Mountain")),
        )
        .with_text("{2}: This creature gains mountainwalk until end of turn."),
    )
}
