use crate::ids::HEARTHBORN_BATTLER;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hearthborn Battler: Haste
// Whenever a player casts their second spell each turn, this creature deals 2 damage to target opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEARTHBORN_BATTLER,
        "Hearthborn Battler",
        "{2}{R}",
        &["Lizard", "Warlock"],
        2,
        3,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::Any, ObjectFilter::spell(), 2),
            vec![TargetSpec::opponent()],
            Effect::damage(2, 0),
        )
        .with_text("Whenever a player casts their second spell each turn, this creature deals 2 damage to target opponent."),
    )
}
