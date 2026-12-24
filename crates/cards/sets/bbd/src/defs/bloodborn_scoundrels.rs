use crate::helpers::*;
use crate::ids::BLOODBORN_SCOUNDRELS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Bloodborn Scoundrels: Assist (Another player can pay up to {5} of this spell's cost.)
// When this creature enters, target opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODBORN_SCOUNDRELS,
        "Bloodborn Scoundrels",
        "{5}{B}",
        &["Vampire", "Rogue"],
        4,
        4,
    )
    .with_ability(Ability::assist())
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![lose(2, PlayerRef::Target(0)), Effect::gain_life(2)]),
        )
        .with_text("When this creature enters, target opponent loses 2 life and you gain 2 life."),
    )
}
