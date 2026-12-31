use crate::helpers::*;
use crate::ids::VENGEFUL_BLOODWITCH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Vengeful Bloodwitch: Whenever this creature or another creature you control dies, target opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENGEFUL_BLOODWITCH,
        "Vengeful Bloodwitch",
        "{1}{B}",
        &["Vampire", "Warlock"],
        1,
        1,
    )
    .with_ability(Ability::triggered(
        Trigger::dies(this_or(creatures_you_control())),
        vec![TargetSpec::opponent()],
        Effect::seq(vec![lose(1, PlayerRef::Target(0)), Effect::gain_life(1)]),
    ).with_text("Whenever this creature or another creature you control dies, target opponent loses 1 life and you gain 1 life."))
}
