use crate::helpers::*;
use crate::ids::EXTENDED_ABSENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Extended Absence: Exile target creature or planeswalker. Extended Absence deals 1 damage to each opponent and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EXTENDED_ABSENCE, "Extended Absence", "{3}{B}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            ping_each_opponent_and_gain(),
        ]),
    )
}
