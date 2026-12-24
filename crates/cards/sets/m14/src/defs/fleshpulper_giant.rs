use crate::ids::FLESHPULPER_GIANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fleshpulper Giant: When this creature enters, you may destroy target creature with toughness 2 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLESHPULPER_GIANT,
        "Fleshpulper Giant",
        "{5}{R}{R}",
        &["Giant"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().max_toughness(2),
            )],
            Effect::Optional {
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            },
        )
        .with_text(
            "When this creature enters, you may destroy target creature with toughness 2 or less.",
        ),
    )
}
