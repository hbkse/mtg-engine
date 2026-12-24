use crate::helpers::*;
use crate::ids::TWINSHOT_SNIPER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Reach, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Twinshot Sniper: Reach
// When this creature enters, it deals 2 damage to any target.
// Channel — {1}{R}, Discard this card: It deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWINSHOT_SNIPER,
        "Twinshot Sniper",
        "{3}{R}",
        &["Goblin", "Archer"],
        2,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("When this creature enters, it deals 2 damage to any target."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}"), Cost::DiscardThis],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("Channel — {1}{R}, Discard this card: It deals 2 damage to any target."),
    )
}
