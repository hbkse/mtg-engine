use crate::helpers::*;
use crate::ids::REFLECTING_POOL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Reflecting Pool: {T}: Add one mana of any type that a land you control could produce.
pub fn card() -> CardDefinition {
    CardDefinition::land(REFLECTING_POOL, "Reflecting Pool").with_ability(tap_mana_ability(
        Effect::produce(ManaProduce::could_produce(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
            false,
        )),
    ))
}
