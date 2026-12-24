use crate::ids::NIMANA_SKYDANCER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Nimana Skydancer: Flash
// Flying
// When this creature enters, target opponent mills two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIMANA_SKYDANCER,
        "Nimana Skydancer",
        "{2}{B}",
        &["Human", "Rogue"],
        2,
        1,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        )
        .with_text("When this creature enters, target opponent mills two cards."),
    )
}
