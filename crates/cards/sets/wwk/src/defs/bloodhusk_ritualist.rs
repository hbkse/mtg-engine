use crate::helpers::*;
use crate::ids::BLOODHUSK_RITUALIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Bloodhusk Ritualist: Multikicker {B} (You may pay an additional {B} any number of times as you cast this spell.)
// When this creature enters, target opponent discards a card for each time it was kicked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODHUSK_RITUALIST,
        "Bloodhusk Ritualist",
        "{2}{B}",
        &["Vampire", "Shaman"],
        2,
        2,
    )
    .with_ability(Ability::multikicker("{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::Discard {
                player: PlayerRef::Target(0),
                count: Some(times_kicked()),
            },
        )
        .with_text(
            "When this creature enters, target opponent discards a card for each time it was kicked.",
        ),
    )
}
