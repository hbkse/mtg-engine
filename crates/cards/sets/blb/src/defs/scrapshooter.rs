use crate::helpers::*;
use crate::ids::SCRAPSHOOTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::TargetSpec;

// Scrapshooter: Gift a card (You may promise an opponent a gift as you cast this spell. If you do, when it enters, they draw a card.)
// Reach
// When this creature enters, if the gift was promised, destroy target artifact or enchantment an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCRAPSHOOTER,
        "Scrapshooter",
        "{1}{G}{G}",
        &["Raccoon", "Archer"],
        4,
        4,
    )
    .gift(Gift::Card)
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::GiftPromised,
            vec![TargetSpec::object(artifact_or_enchantment().opponent_controls())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, if the gift was promised, destroy target artifact or enchantment an opponent controls."),
    )
}
