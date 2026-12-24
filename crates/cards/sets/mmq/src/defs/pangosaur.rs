use crate::ids::PANGOSAUR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};

// Pangosaur: Whenever a player plays a land, return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PANGOSAUR, "Pangosaur", "{2}{G}{G}", &["Dinosaur"], 6, 6).with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::LandPlayed).by(Who::Any)),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("Whenever a player plays a land, return this creature to its owner's hand."),
    )
}
