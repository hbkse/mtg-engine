use crate::helpers::*;
use crate::ids::LOOT_THE_PATHFINDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::TargetSpec;

// Loot, the Pathfinder: Double strike, vigilance, haste
// Exhaust — {G}, {T}: Add three mana of any one color. (Activate each exhaust ability only once.)
// Exhaust — {U}, {T}: Draw three cards.
// Exhaust — {R}, {T}: Loot deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOOT_THE_PATHFINDER,
        "Loot, the Pathfinder",
        "{2}{G}{U}{R}",
        &["Beast", "Noble"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::DoubleStrike, Keyword::Vigilance, Keyword::Haste])
    // Rules 702.177a / 605.1a: an exhaust mana ability, without the stack.
    .with_ability(Ability::exhaust_mana(
        vec![Cost::Mana(cost("{G}")), Cost::Tap],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 3,
        }),
    ))
    .with_ability(
        Ability::exhaust(
            vec![Cost::Mana(cost("{U}")), Cost::Tap],
            vec![],
            Effect::draw(3),
            false,
        )
        .with_text("Exhaust — {U}, {T}: Draw three cards."),
    )
    .with_ability(
        Ability::exhaust(
            vec![Cost::Mana(cost("{R}")), Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(3, 0),
            false,
        )
        .with_text("Exhaust — {R}, {T}: Loot deals 3 damage to any target."),
    )
}
