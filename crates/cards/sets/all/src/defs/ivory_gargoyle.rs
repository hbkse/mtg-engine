use crate::helpers::*;
use crate::ids::IVORY_GARGOYLE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::turn::Step;

// Ivory Gargoyle: Flying
// When this creature dies, return it to the battlefield under its owner's control at the beginning of the next end step and you skip your next draw step.
// {4}{W}: Exile this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IVORY_GARGOYLE,"Ivory Gargoyle","{4}{W}",&["Gargoyle"],2,2)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::this_dies(), vec![], Effect::seq(vec![at_next_end_step(Effect::PutOntoBattlefield { what: Objects::Triggering, owner_controls: true, tapped: false, counters: vec![], under: None, attached_to: None }), Effect::SkipNextStep { player: PlayerRef::Controller, step: Step::Draw }])).with_text("When this creature dies, return it to the battlefield under its owner's control at the beginning of the next end step and you skip your next draw step."))
.with_ability(Ability::activated(vec![mana("{4}{W}")], vec![], Effect::exile(Objects::This)).with_text("{4}{W}: Exile this creature."))
}
