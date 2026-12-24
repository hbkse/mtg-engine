use crate::ids::CORRIDOR_MONITOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Corridor Monitor: When this creature enters, untap target artifact or creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORRIDOR_MONITOR,
        "Corridor Monitor",
        "{1}{U}",
        &["Construct"],
        1,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .with_type(CardType::Artifact)
                    .you_control(),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("When this creature enters, untap target artifact or creature you control."),
    )
}
