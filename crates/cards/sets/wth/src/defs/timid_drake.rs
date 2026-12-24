use crate::ids::TIMID_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Timid Drake: Flying
// When another creature enters, return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TIMID_DRAKE, "Timid Drake", "{2}{U}", &["Drake"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::creature().other()),
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("When another creature enters, return this creature to its owner's hand."),
        )
}
