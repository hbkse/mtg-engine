use crate::helpers::*;
use crate::ids::TANGLEBLOOM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tanglebloom: {1}, {T}: You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TANGLEBLOOM, "Tanglebloom", "{1}").with_ability(
        Ability::activated(vec![mana("{1}"), Cost::Tap], vec![], Effect::gain_life(1))
            .with_text("{1}, {T}: You gain 1 life."),
    )
}
