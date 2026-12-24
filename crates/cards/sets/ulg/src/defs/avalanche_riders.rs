use crate::ids::AVALANCHE_RIDERS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Avalanche Riders: Haste
// Echo {3}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// When this creature enters, destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVALANCHE_RIDERS,
        "Avalanche Riders",
        "{3}{R}",
        &["Human", "Nomad"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::echo("{3}{R}"))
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
