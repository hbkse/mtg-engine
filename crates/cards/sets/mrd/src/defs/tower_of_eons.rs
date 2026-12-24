use crate::helpers::*;
use crate::ids::TOWER_OF_EONS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tower of Eons: {8}, {T}: You gain 10 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TOWER_OF_EONS, "Tower of Eons", "{4}").with_ability(
        Ability::activated(vec![mana("{8}"), Cost::Tap], vec![], Effect::gain_life(10))
            .with_text("{8}, {T}: You gain 10 life."),
    )
}
