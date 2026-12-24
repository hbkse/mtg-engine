use crate::ids::MUGGING;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mugging: Mugging deals 2 damage to target creature. That creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MUGGING, "Mugging", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(2, 0),
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        ]),
    )
}
