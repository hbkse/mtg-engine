use crate::ids::GRAVEGOUGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gravegouger: When this creature enters, exile up to two target cards from a single graveyard.
// When this creature leaves the battlefield, return the exiled cards to their owner's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRAVEGOUGER, "Gravegouger", "{2}{B}", &["Nightmare", "Horror"], 2, 2)
    // Rules 607.1, 607.2a: exiled "with" it, for its leaves ability.
    .with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional(), TargetSpec::object(ObjectFilter::card_in_graveyard()).optional().same_zone_as(0)], Effect::ExileWithSource(Objects::EachTarget)).with_text("When this creature enters, exile up to two target cards from a single graveyard."))
    .with_ability(Ability::triggered(Trigger::this_leaves(), vec![], Effect::PutIntoGraveyard(Objects::ExiledWithThis)).with_text("When this creature leaves the battlefield, return the exiled cards to their owner's graveyard."))
}
