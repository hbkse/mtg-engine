use crate::ids::HULKING_RAPTOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::turn::Step;

// Hulking Raptor: Ward {2}
// At the beginning of your first main phase, add {G}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HULKING_RAPTOR,
        "Hulking Raptor",
        "{2}{G}{G}",
        &["Dinosaur"],
        5,
        3,
    )
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        // Rule 505.1a: the first main phase is the precombat one.
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green, ManaType::Green])),
        )
        .with_text("At the beginning of your first main phase, add {G}{G}."),
    )
}
