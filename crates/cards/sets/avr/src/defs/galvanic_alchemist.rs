use crate::helpers::*;
use crate::ids::GALVANIC_ALCHEMIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Galvanic Alchemist: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as this creature is paired with another creature, each of those creatures has "{2}{U}: Untap this creature."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALVANIC_ALCHEMIST,
        "Galvanic Alchemist",
        "{2}{U}",
        &["Human", "Wizard"],
        1,
        4,
    )
    .soulbond()
    .with_ability(Ability::paired_creatures_have(
        Ability::activated(vec![mana("{2}{U}")], vec![], Effect::Untap(Objects::This))
            .with_text("{2}{U}: Untap this creature."),
    ))
}
