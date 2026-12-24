use crate::ids::TIGER_SEAL;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Tiger-Seal: Vigilance
// At the beginning of your upkeep, tap this creature.
// Whenever you draw your second card each turn, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TIGER_SEAL, "Tiger-Seal", "{U}", &["Cat", "Seal"], 3, 3)
        .with_keywords(&[Vigilance])
        .with_ability(
            Ability::triggered(Trigger::your_upkeep(), vec![], Effect::Tap(Objects::This))
                .with_text("At the beginning of your upkeep, tap this creature."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::draws(Who::You, Some(2)),
                vec![],
                Effect::Untap(Objects::This),
            )
            .with_text("Whenever you draw your second card each turn, untap this creature."),
        )
}
