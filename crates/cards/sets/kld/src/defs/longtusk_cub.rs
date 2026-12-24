use crate::helpers::*;
use crate::ids::LONGTUSK_CUB;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Longtusk Cub: Whenever this creature deals combat damage to a player, you get {E}{E} (two energy counters).
// Pay {E}{E}: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LONGTUSK_CUB, "Longtusk Cub", "{1}{G}", &["Cat"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::energy(PlayerRef::Controller, 2),
            )
            .with_text("Whenever this creature deals combat damage to a player, you get {E}{E} (two energy counters)."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::PayEnergy(2)],
                vec![],
                plus_one_counter(Objects::This),
            )
            .with_text("Pay {E}{E}: Put a +1/+1 counter on this creature."),
        )
}
