use crate::helpers::*;
use crate::ids::LOYAL_SUBORDINATE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Loyal Subordinate: Menace (This creature can't be blocked except by two or more creatures.)
// Lieutenant — At the beginning of combat on your turn, if you control your commander, each opponent loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOYAL_SUBORDINATE, "Loyal Subordinate", "{2}{B}", &["Zombie"], 3, 1)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                you_control_your_commander(),
                vec![],
                lose(3, PlayerRef::EachOpponent),
            )
            .with_text("Lieutenant — At the beginning of combat on your turn, if you control your commander, each opponent loses 3 life."),
        )
}
