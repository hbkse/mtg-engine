use crate::helpers::*;
use crate::ids::QUARTZWOOD_CRASHER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;

// Quartzwood Crasher: Trample
// Whenever one or more creatures you control with trample deal combat damage to a player, create an X/X green Dinosaur Beast creature token with trample, where X is the amount of damage those creatures dealt to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(QUARTZWOOD_CRASHER, "Quartzwood Crasher", "{2}{R}{R}{G}", &["Dinosaur", "Beast"], 6, 6)
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::triggered(
        Trigger::OneOrMore(
            EventFilter::player_dealt_damage(Who::Any, Some(true))
                .source(creatures_you_control().with_keyword(Keyword::Trample)),
        ),
        vec![],
        Effect::sized_tokens(
            token("iko", token_ids::DINOSAUR_BEAST),
            Amount::Fixed(1),
            // Rule 603.2c: the damage those creatures dealt together, in
            // the combat damage step that triggered this.
            Amount::SumEvents {
                event: EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(creatures_you_control().with_keyword(Keyword::Trample)),
                window: Window::ThisStep,
            },
        ),
    )
    .with_text("Whenever one or more creatures you control with trample deal combat damage to a player, create an X/X green Dinosaur Beast creature token with trample, where X is the amount of damage those creatures dealt to that player."))
}
