use crate::ids::RAGE_OF_PURPHOROS;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rage of Purphoros: Rage of Purphoros deals 4 damage to target creature. It can't be regenerated this turn. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RAGE_OF_PURPHOROS, "Rage of Purphoros", "{4}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(4, 0),
            Effect::restrict(Objects::Target(0), Restriction::CantBeRegenerated),
            Effect::scry(1),
        ]),
    )
}
