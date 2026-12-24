use crate::helpers::*;
use crate::ids::GUTSPLITTER_GANG;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Gutsplitter Gang: At the beginning of your first main phase, you may blight 2. If you don't, you lose 3 life. (To blight 2, put two -1/-1 counters on a creature you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUTSPLITTER_GANG,
        "Gutsplitter Gang",
        "{3}{B}",
        &["Goblin", "Berserker"],
        6,
        6,
    )
    .with_ability(
        Ability::triggered(
            // Rule 505.1a: the precombat main phase is the first.
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            vec![],
            Effect::Blight {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
                optional: true,
                then: None,
                otherwise: Some(Box::new(lose(3, PlayerRef::Controller))),
            },
        )
        .with_text("At the beginning of your first main phase, you may blight 2. If you don't, you lose 3 life."),
    )
}
