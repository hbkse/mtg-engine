use crate::helpers::*;
use crate::ids::SANCTUM_OF_FRUITFUL_HARVEST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::turn::Step;

// Sanctum of Fruitful Harvest: At the beginning of your first main phase, add X mana of any one color, where X is the number of Shrines you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        SANCTUM_OF_FRUITFUL_HARVEST,
        "Sanctum of Fruitful Harvest",
        "{2}{G}",
    )
    .legendary()
    .with_subtypes(&["Shrine"])
    .with_ability(
        // Rule 605.5a: it adds mana but doesn't trigger from a mana
        // ability, so it uses the stack; X is counted as it resolves.
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: all_colors(),
                count: shrines_you_control(),
            }),
        )
        .with_text("At the beginning of your first main phase, add X mana of any one color, where X is the number of Shrines you control."),
    )
}
