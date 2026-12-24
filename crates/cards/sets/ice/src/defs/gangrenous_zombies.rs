use crate::helpers::ice_age::snow;
use crate::helpers::*;
use crate::ids::GANGRENOUS_ZOMBIES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Gangrenous Zombies: {T}, Sacrifice this creature: This creature deals 1 damage to each creature and each player. If you control a snow Swamp, this creature deals 2 damage to each creature and each player instead.
pub fn card() -> CardDefinition {
    let deals = |n| {
        Effect::damage(
            n,
            DamageTo::Several(vec![
                DamageTo::Each(ObjectFilter::creature()),
                DamageTo::Players(PlayerRef::EachPlayer),
            ]),
        )
    };
    CardDefinition::creature(GANGRENOUS_ZOMBIES,"Gangrenous Zombies","{1}{B}{B}",&["Zombie"],2,2)
.with_ability(Ability::activated(vec![Cost::Tap, Cost::SacrificeThis], vec![], Effect::if_else(you_control_one(snow("Swamp")), deals(2), deals(1))).with_text("{T}, Sacrifice this creature: This creature deals 1 damage to each creature and each player. If you control a snow Swamp, this creature deals 2 damage to each creature and each player instead."))
}
