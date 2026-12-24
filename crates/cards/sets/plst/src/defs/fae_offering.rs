use crate::helpers::*;
use crate::ids::FAE_OFFERING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Fae Offering: At the beginning of each end step, if you've cast both a creature spell and a noncreature spell this turn, create a Clue token, a Food token, and a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FAE_OFFERING, "Fae Offering", "{2}{G}").with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::All(vec![
                Condition::happened_this_turn(EventFilter::cast(
                    Who::You,
                    ObjectFilter::spell().with_type(CardType::Creature),
                )),
                Condition::happened_this_turn(EventFilter::cast(Who::You, noncreature_spell())),
            ]),
            vec![],
            Effect::create_together(vec![
                Effect::create_tokens(token("mh2", token_ids::CLUE), 1),
                Effect::create_tokens(token("mh2", token_ids::FOOD), 1),
                Effect::create_tokens(token("mh2", token_ids::TREASURE), 1),
            ]),
        )
        .with_text("At the beginning of each end step, if you've cast both a creature spell and a noncreature spell this turn, create a Clue token, a Food token, and a Treasure token."),
    )
}
