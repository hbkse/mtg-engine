use crate::helpers::*;
use crate::ids::PARDIC_LANCER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Pardic Lancer: Discard a card at random: This creature gets +1/+0 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PARDIC_LANCER, "Pardic Lancer", "{4}{R}", &["Human", "Barbarian"], 3, 2)
    .with_ability(Ability::activated(vec![Cost::DiscardAtRandom], vec![], pump_and_grant(Objects::This, 1, 0, Keyword::FirstStrike)).with_text("Discard a card at random: This creature gets +1/+0 and gains first strike until end of turn."))
}
