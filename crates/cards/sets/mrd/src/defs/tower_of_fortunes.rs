use crate::helpers::*;
use crate::ids::TOWER_OF_FORTUNES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tower of Fortunes: {8}, {T}: Draw four cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TOWER_OF_FORTUNES, "Tower of Fortunes", "{4}").with_ability(
        Ability::activated(vec![mana("{8}"), Cost::Tap], vec![], Effect::draw(4))
            .with_text("{8}, {T}: Draw four cards."),
    )
}
