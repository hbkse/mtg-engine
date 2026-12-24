use crate::helpers::*;
use crate::ids::LOYAL_RETAINERS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Loyal Retainers: Sacrifice this creature: Return target legendary creature card from your graveyard to the battlefield. Activate only during your turn, before attackers are declared.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOYAL_RETAINERS, "Loyal Retainers", "{2}{W}", &["Human", "Advisor"], 1, 1).with_ability(before_attackers_on_your_turn(Ability::activated(vec![Cost::SacrificeThis], vec![TargetSpec::object(creature_card_in_your_graveyard().supertype(Supertype::Legendary))], Effect::PutOntoBattlefield { what: Objects::Target(0), owner_controls: false, under: None, attached_to: None, tapped: false, counters: vec![] })).with_text("Sacrifice this creature: Return target legendary creature card from your graveyard to the battlefield. Activate only during your turn, before attackers are declared."))
}
