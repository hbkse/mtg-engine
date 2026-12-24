use crate::helpers::*;
use crate::ids::ALICIA_MASTERS_SKILLED_SCULPTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Alicia Masters, Skilled Sculptor: At the beginning of combat on your turn, if you've cast a noncreature spell this turn, create a Treasure token.
// Sense the Good — At the beginning of your end step, each player gains control of all creatures they own.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALICIA_MASTERS_SKILLED_SCULPTOR, "Alicia Masters, Skilled Sculptor", "{1}{R}", &["Human", "Artificer"], 0, 4)
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            Condition::happened_this_turn(EventFilter::cast(Who::You, noncreature_spell())),
            vec![],
            Effect::create_tokens(token("msc", token_ids::TREASURE), 1),
        )
        .with_text("At the beginning of combat on your turn, if you've cast a noncreature spell this turn, create a Treasure token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::GainControl {
                    what: Objects::Matching(
                        ObjectFilter::creature().owned_by(ControllerFilter::ThatPlayer),
                    ),
                    player: PlayerRef::ThatPlayer,
                    until_end_of_turn: false,
                }),
            },
        )
        .with_text("Sense the Good — At the beginning of your end step, each player gains control of all creatures they own."),
    )
}
