use crate::ids::IRIDESCENT_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Iridescent Drake: Flying
// When this creature enters, put target Aura card from a graveyard onto the battlefield under your control attached to this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IRIDESCENT_DRAKE, "Iridescent Drake", "{3}{U}", &["Drake"], 2, 2)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::object(ObjectFilter::card_in_graveyard().subtype("Aura"))], Effect::PutOntoBattlefield { what: Objects::Target(0), owner_controls: false, under: Some(PlayerRef::Controller), attached_to: Some(Objects::This), tapped: false, counters: vec![] }).with_text("When this creature enters, put target Aura card from a graveyard onto the battlefield under your control attached to this creature."))
}
