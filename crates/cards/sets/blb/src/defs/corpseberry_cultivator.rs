use crate::helpers::*;
use crate::ids::CORPSEBERRY_CULTIVATOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::turn::Step;

// Corpseberry Cultivator: At the beginning of combat on your turn, you may forage. (Exile three cards from your graveyard or sacrifice a Food.)
// Whenever you forage, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORPSEBERRY_CULTIVATOR,
        "Corpseberry Cultivator",
        "{1}{B/G}{B/G}",
        &["Squirrel", "Warlock"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Forage,
                then: None,
                otherwise: None,
            },
        )
        .with_text("At the beginning of combat on your turn, you may forage."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::forages(Who::You),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever you forage, put a +1/+1 counter on this creature."),
    )
}
