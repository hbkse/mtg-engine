use crate::helpers::*;
use crate::ids::SLAUGHTER_DRONE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Slaughter Drone: Devoid (This card has no color.)
// {C}: This creature gains deathtouch until end of turn. (Any amount of damage it deals to a creature is enough to destroy it. {C} represents colorless mana.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SLAUGHTER_DRONE, "Slaughter Drone", "{1}{B}", &["Eldrazi", "Drone"], 2, 2)
        .devoid()
        .with_ability(
            Ability::activated(
                vec![mana("{C}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Deathtouch),
            )
            .with_text("{C}: This creature gains deathtouch until end of turn. (Any amount of damage it deals to a creature is enough to destroy it. {C} represents colorless mana.)"),
        )
}
