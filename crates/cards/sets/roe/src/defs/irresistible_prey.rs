use crate::ids::IRRESISTIBLE_PREY;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;

// Irresistible Prey: Target creature must be blocked this turn if able.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IRRESISTIBLE_PREY, "Irresistible Prey", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::restrict(Objects::Target(0), Restriction::must_be_blocked_if_able()),
            Effect::draw(1),
        ]),
    )
}
