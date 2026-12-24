use crate::helpers::*;
use crate::ids::WRATH_OF_THE_BLOODMANE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Wrath of the Bloodmane: This spell costs {1} less to cast if you control a legendary creature. Wrath of the Bloodmane deals 4 damage to target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WRATH_OF_THE_BLOODMANE, "Wrath of the Bloodmane", "{2}{R}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(you_control_one(
                creatures_you_control().supertype(Supertype::Legendary),
            )),
        })
        .spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::damage(4, 0),
        )
}
