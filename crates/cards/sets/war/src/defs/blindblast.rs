use crate::ids::BLINDBLAST;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::*;

// Blindblast: Blindblast deals 1 damage to target creature. That creature can't block this turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLINDBLAST, "Blindblast", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(1, 0),
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
            Effect::draw(1),
        ]),
    )
}
