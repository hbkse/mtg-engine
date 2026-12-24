use crate::helpers::*;
use crate::ids::ODIOUS_TROW;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Odious Trow: {1}{B/G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ODIOUS_TROW, "Odious Trow", "{B/G}", &["Troll"], 1, 1).with_ability(
        Ability::activated(
            vec![mana("{1}{B/G}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{1}{B/G}: Regenerate this creature."),
    )
}
