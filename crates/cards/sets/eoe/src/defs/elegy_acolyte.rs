use crate::helpers::*;
use crate::ids::ELEGY_ACOLYTE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;

// Elegy Acolyte: Lifelink
// Whenever one or more creatures you control deal combat damage to a player, you draw a card and lose 1 life.
// Void — At the beginning of your end step, if a nonland permanent left the battlefield this turn or a spell was warped this turn, create a 2/2 colorless Robot artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELEGY_ACOLYTE,
        "Elegy Acolyte",
        "{2}{B}{B}",
        &["Human", "Cleric"],
        4,
        4,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(creatures_you_control()),
            ),
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("Whenever one or more creatures you control deal combat damage to a player, you draw a card and lose 1 life."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::void(),
            vec![],
            Effect::create_tokens(token("eoe", token_ids::ROBOT_2_2_COLORLESS), 1),
        )
        .with_text("Void — At the beginning of your end step, if a nonland permanent left the battlefield this turn or a spell was warped this turn, create a 2/2 colorless Robot artifact creature token."),
    )
}
