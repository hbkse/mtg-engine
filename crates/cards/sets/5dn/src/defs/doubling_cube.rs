use crate::helpers::*;
use crate::ids::DOUBLING_CUBE;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Doubling Cube: {3}, {T}: Double the amount of each type of unspent mana you have.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DOUBLING_CUBE, "Doubling Cube", "{2}").with_ability(mana_ability(
        vec![mana("{3}"), Cost::Tap],
        Effect::DoubleMana,
    ))
}
