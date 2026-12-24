use crate::helpers::*;
use crate::ids::LYLA_HOLOGRAPHIC_ASSISTANT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Lyla, Holographic Assistant: Whenever you draw a card, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LYLA_HOLOGRAPHIC_ASSISTANT,
        "Lyla, Holographic Assistant",
        "{3}{U}",
        &["Illusion", "Advisor"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![TargetSpec::creature()],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("Whenever you draw a card, put a +1/+1 counter on target creature."),
    )
}
