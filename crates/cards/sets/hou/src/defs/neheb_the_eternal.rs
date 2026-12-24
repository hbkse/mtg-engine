use crate::ids::NEHEB_THE_ETERNAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::turn::*;
// Afflict 3 (Whenever this creature becomes blocked, defending player loses 3 life.)
// At the beginning of each of your postcombat main phases, add {R} for each 1 life your opponents have lost this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEHEB_THE_ETERNAL,
        "Neheb, the Eternal",
        "{3}{R}{R}",
        &["Zombie", "Minotaur", "Warrior"],
        4,
        6,
    )
    .legendary()
    .with_ability(Ability::afflict(3))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PostcombatMain, Who::You),
            vec![],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: vec![ManaType::Red],
                count: Amount::SumEvents {
                    event: EventFilter::life_lost(Who::Opponent),
                    window: Window::ThisTurn,
                },
            }),
        )
        .with_text("At the beginning of each of your postcombat main phases, add {R} for each 1 life your opponents have lost this turn."),
    )
}
