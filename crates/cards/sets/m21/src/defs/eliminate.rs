use crate::helpers::*;
use crate::ids::ELIMINATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Eliminate: Destroy target creature or planeswalker with mana value 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ELIMINATE, "Eliminate", "{1}{B}").spell(
        vec![TargetSpec::object(
            creature_or_planeswalker().max_mana_value(3),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
