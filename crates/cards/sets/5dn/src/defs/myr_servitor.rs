use crate::ids::MYR_SERVITOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Myr Servitor: At the beginning of your upkeep, if this creature is on the battlefield, each player returns all cards named Myr Servitor from their graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYR_SERVITOR, "Myr Servitor", "{1}", &["Myr"], 1, 1)
.also_type(CardType::Artifact)
.with_ability(Ability::triggered_if(Trigger::your_upkeep(), Condition::this_on_battlefield(), vec![], Effect::PutOntoBattlefield { what: Objects::Matching(ObjectFilter::card_in_graveyard().named("Myr Servitor")), owner_controls: true, under: None, attached_to: None, tapped: false, counters: vec![] }).with_text("At the beginning of your upkeep, if this creature is on the battlefield, each player returns all cards named Myr Servitor from their graveyard to the battlefield."))
}
