use crate::ids::ENTER_THE_ENIGMA;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Enter the Enigma: Target creature can't be blocked this turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ENTER_THE_ENIGMA, "Enter the Enigma", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            Effect::draw(1),
        ]),
    )
}
