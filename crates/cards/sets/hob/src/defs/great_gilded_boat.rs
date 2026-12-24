use crate::ids::GREAT_GILDED_BOAT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Great Gilded Boat: Whenever you attack, recruit. (Draw a card, then discard a card. If you discarded a nonland card, create a 1/1 white Human Soldier creature token.)
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GREAT_GILDED_BOAT, "Great Gilded Boat", "{2}{U}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_ability(
            Ability::triggered(Trigger::attack(Who::You, 1), vec![], Effect::recruit())
                .with_text("Whenever you attack, recruit."),
        )
        .with_ability(Ability::crew(2))
}
