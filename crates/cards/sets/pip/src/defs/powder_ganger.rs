use crate::ids::POWDER_GANGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Powder Ganger: Squad {2} (As an additional cost to cast this spell, you may pay {2} any number of times. When this creature enters, create that many tokens that are copies of it.)
// When this creature enters, destroy up to one target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POWDER_GANGER,
        "Powder Ganger",
        "{2}{R}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .squad("{2}")
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact))
                    .optional(),
            ],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy up to one target artifact."),
    )
}
