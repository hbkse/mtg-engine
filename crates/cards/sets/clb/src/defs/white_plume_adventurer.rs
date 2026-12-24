use crate::helpers::*;
use crate::ids::WHITE_PLUME_ADVENTURER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::turn::Step;

// White Plume Adventurer: When this creature enters, you take the initiative.
// At the beginning of each opponent's upkeep, untap a creature you control. If you've completed a dungeon, untap all creatures you control instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHITE_PLUME_ADVENTURER,
        "White Plume Adventurer",
        "{2}{W}",
        &["Orc", "Cleric"],
        3,
        3,
    )
    .with_ability(Ability::when_enters(Effect::take_the_initiative()).with_text("When this creature enters, you take the initiative."))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Opponent),
            vec![],
            Effect::if_else(
                Condition::completed_dungeon(None),
                Effect::Untap(Objects::Matching(creatures_you_control())),
                // Rule 608.2d: only a tapped one can be untapped.
                Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        creatures_you_control().tapped(true),
                        1,
                    )
                    .named("chosen"),
                    Effect::Untap(Objects::named("chosen")),
                ]),
            ),
        )
        .with_text("At the beginning of each opponent's upkeep, untap a creature you control. If you've completed a dungeon, untap all creatures you control instead."),
    )
}
