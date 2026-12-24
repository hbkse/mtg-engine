use crate::ids::NETWORK_DISRUPTOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Network Disruptor: Flying
// When this creature enters, tap target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NETWORK_DISRUPTOR,
        "Network Disruptor",
        "{U}",
        &["Moonfolk", "Rogue"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::permanent()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("When this creature enters, tap target permanent."),
    )
}
