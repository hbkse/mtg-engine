use crate::ids::INTREPID_OUTLANDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Intrepid Outlander: Reach
// Pack tactics — Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this combat, venture into the dungeon. (Enter the first room or advance to the next room.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INTREPID_OUTLANDER,
        "Intrepid Outlander",
        "{1}{G}",
        &["Orc", "Ranger"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Reach])
    // Rules 207.2c / 603.4 / 701.49.
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::attacked_with_total_power(6),
            vec![],
            Effect::venture(),
        )
        .with_text("Pack tactics — Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this combat, venture into the dungeon."),
    )
}
