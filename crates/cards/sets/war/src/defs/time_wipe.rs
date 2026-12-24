use crate::helpers::*;
use crate::ids::TIME_WIPE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Time Wipe: Return a creature you control to its owner's hand, then destroy all creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TIME_WIPE, "Time Wipe", "{2}{W}{W}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1)
                .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
        ]),
    )
}
