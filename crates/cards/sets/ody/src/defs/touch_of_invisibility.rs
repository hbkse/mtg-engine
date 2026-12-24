use crate::ids::TOUCH_OF_INVISIBILITY;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Touch of Invisibility: Target creature can't be blocked this turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TOUCH_OF_INVISIBILITY, "Touch of Invisibility", "{3}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            Effect::draw(1),
        ]),
    )
}
