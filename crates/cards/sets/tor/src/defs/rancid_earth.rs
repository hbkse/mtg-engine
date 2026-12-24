use crate::helpers::*;
use crate::ids::RANCID_EARTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rancid Earth: Destroy target land.
// Threshold — If there are seven or more cards in your graveyard, instead destroy that land and Rancid Earth deals 1 damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RANCID_EARTH, "Rancid Earth", "{1}{B}{B}").spell(
        vec![target_land()],
        Effect::if_else(
            threshold(),
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                damage_each_creature_and_player(ObjectFilter::creature(), 1),
            ]),
            Effect::Destroy(Objects::Target(0)),
        ),
    )
}
