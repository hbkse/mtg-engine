use crate::ids::RAVAGING_HORDE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ravaging Horde: When this creature enters, destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVAGING_HORDE,
        "Ravaging Horde",
        "{3}{R}{R}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target land."),
    )
}
