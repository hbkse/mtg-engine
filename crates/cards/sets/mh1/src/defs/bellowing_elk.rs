use crate::helpers::*;
use crate::ids::BELLOWING_ELK;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Bellowing Elk: As long as you had another creature enter the battlefield under your control this turn, this creature has trample and indestructible.
pub fn card() -> CardDefinition {
    let has = |keyword| {
        Ability::as_long_as(
            Condition::happened_this_turn(EventFilter::enters(creatures_you_control().other())),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(keyword)),
            },
        )
    };
    CardDefinition::creature(BELLOWING_ELK, "Bellowing Elk", "{3}{G}", &["Elk"], 4, 2)
        .with_ability(has(Keyword::Trample))
        .with_ability(has(Keyword::Indestructible))
}
