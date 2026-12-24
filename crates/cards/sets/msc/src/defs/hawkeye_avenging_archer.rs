use crate::helpers::*;
use crate::ids::HAWKEYE_AVENGING_ARCHER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Hawkeye, Avenging Archer: Reach
// Whenever a creature an opponent controls dies, if Hawkeye dealt damage to it this turn, draw a card.
// {T}: Hawkeye deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAWKEYE_AVENGING_ARCHER,
        "Hawkeye, Avenging Archer",
        "{2}{U}{R}",
        &["Human", "Archer", "Hero"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        // The "if" (rule 603.4) is judged as the creature dies: what
        // happened this turn can't change before this resolves.
        Ability::triggered(
            Trigger::dies(opponents_creature().damaged_by_source()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a creature an opponent controls dies, if Hawkeye dealt damage to it this turn, draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: Hawkeye deals 1 damage to any target."),
    )
}
