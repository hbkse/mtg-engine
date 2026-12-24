use crate::ids::BOILING_BLOOD;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Boiling Blood: Target creature attacks this turn if able.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BOILING_BLOOD, "Boiling Blood", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::restrict(Objects::Target(0), Restriction::attacks_this_turn_if_able()),
            Effect::draw(1),
        ]),
    )
}
