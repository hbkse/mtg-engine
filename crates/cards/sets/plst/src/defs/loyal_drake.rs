use crate::helpers::*;
use crate::ids::LOYAL_DRAKE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Loyal Drake: Flying
// Lieutenant — At the beginning of combat on your turn, if you control your commander, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOYAL_DRAKE, "Loyal Drake", "{2}{U}", &["Drake"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                you_control_your_commander(),
                vec![],
                Effect::draw(1),
            )
            .with_text("Lieutenant — At the beginning of combat on your turn, if you control your commander, draw a card."),
        )
}
