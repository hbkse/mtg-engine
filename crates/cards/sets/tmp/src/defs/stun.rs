use crate::ids::STUN;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Stun: Target creature can't block this turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STUN, "Stun", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
            Effect::draw(1),
        ]),
    )
}
