use crate::helpers::*;
use crate::ids::STALKING_DRONE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Stalking Drone: Devoid (This card has no color.)
// {C}: This creature gets +1/+2 until end of turn. Activate only once each turn. ({C} represents colorless mana.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(STALKING_DRONE, "Stalking Drone", "{1}{G}", &["Eldrazi", "Drone"], 2, 2)
        .devoid()
        .with_ability(
            Ability::activated(vec![mana("{C}")], vec![], Effect::pump_self(1, 2))
                .activate_only_once_each_turn()
                .with_text("{C}: This creature gets +1/+2 until end of turn. Activate only once each turn. ({C} represents colorless mana.)"),
        )
}
