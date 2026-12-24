use crate::ids::CLOCK_OF_OMENS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Clock of Omens: Tap two untapped artifacts you control: Untap target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CLOCK_OF_OMENS, "Clock of Omens", "{4}").with_ability(
        Ability::activated(
            vec![Cost::tap_matching(
                ObjectFilter::permanent().with_type(Artifact).you_control(),
                2,
            )],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Artifact),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("Tap two untapped artifacts you control: Untap target artifact."),
    )
}
