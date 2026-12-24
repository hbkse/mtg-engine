use crate::helpers::*;
use crate::ids::CRACKLING_DOOM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Crackling Doom: Crackling Doom deals 2 damage to each opponent. Each opponent sacrifices a creature with the greatest power among creatures that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRACKLING_DOOM, "Crackling Doom", "{R}{W}{B}").spell(
        vec![],
        Effect::seq(vec![
            damage_each_opponent(2),
            Effect::PlayerSacrifices {
                // Rule 101.4: each player chooses in turn order, then all of them
                // are sacrificed at once.
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::creature().greatest_power_among_its_controllers(),
                count: Amount::Fixed(1),
            },
        ]),
    )
}
