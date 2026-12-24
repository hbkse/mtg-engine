use crate::helpers::*;
use crate::ids::SKOPHOS_MAZE_WARDEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Skophos Maze-Warden: {1}: This creature gets +1/-1 until end of turn.
// Whenever another creature becomes the target of an ability of a land you control named Labyrinth of Skophos, you may have this creature fight that creature. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKOPHOS_MAZE_WARDEN,
        "Skophos Maze-Warden",
        "{3}{R}",
        &["Minotaur", "Warrior"],
        3,
        4,
    )
    .with_ability(
        Ability::activated(vec![mana("{1}")], vec![], Effect::pump_self(1, -1))
            .with_text("{1}: This creature gets +1/-1 until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            // Rule 113.7a: the targeting ability's source.
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(ObjectFilter::creature().other())
                    .with(EventPredicate::AbilitySource(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control()
                            .named("Labyrinth of Skophos"),
                    )),
            ),
            vec![],
            // Rule 603.2: "that creature" became the ability's target.
            Effect::Optional {
                effect: Box::new(Effect::Fight {
                    a: Objects::This,
                    b: Objects::TriggeringOther,
                }),
            },
        )
        .with_text("Whenever another creature becomes the target of an ability of a land you control named Labyrinth of Skophos, you may have this creature fight that creature."),
    )
}
