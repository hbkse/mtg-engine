use crate::ids::KELDON_VANDALS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Keldon Vandals: Echo {2}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// When this creature enters, destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KELDON_VANDALS,
        "Keldon Vandals",
        "{2}{R}",
        &["Human", "Rogue"],
        4,
        1,
    )
    .with_ability(Ability::echo("{2}{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target artifact."),
    )
}
