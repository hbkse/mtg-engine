use crate::ids::OBEKA_SPLITTER_OF_SECONDS;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::turn::Step;

// Obeka, Splitter of Seconds: Menace
// Whenever Obeka deals combat damage to a player, you get that many additional upkeep steps after this phase.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OBEKA_SPLITTER_OF_SECONDS,
        "Obeka, Splitter of Seconds",
        "{1}{U}{B}{R}",
        &["Ogre", "Warlock"],
        2,
        5,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::AdditionalStepsAfterPhase {
                step: Step::Upkeep,
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever Obeka deals combat damage to a player, you get that many additional upkeep steps after this phase."),
    )
}
