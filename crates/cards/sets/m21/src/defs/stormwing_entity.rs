use crate::helpers::*;
use crate::ids::STORMWING_ENTITY;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::EventFilter;

// Stormwing Entity: This spell costs {2}{U} less to cast if you've cast an instant or sorcery spell this turn.
// Flying
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// When this creature enters, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMWING_ENTITY,
        "Stormwing Entity",
        "{3}{U}{U}",
        &["Elemental"],
        3,
        3,
    )
    // This spell's own cast event is recorded only after its costs are
    // paid (601.2i), and it's a creature spell anyway.
    .with_ability(Ability::CostsLessMana {
        mana: cost("{2}{U}"),
        times: Amount::IfElse {
            condition: Box::new(Condition::happened_this_turn(EventFilter::cast(
                Who::You,
                instant_or_sorcery_spell(),
            ))),
            then: Box::new(Amount::Fixed(1)),
            otherwise: Box::new(Amount::Fixed(0)),
        },
    })
    .with_keywords(&[Flying])
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::scry(2))
            .with_text("When this creature enters, scry 2."),
    )
}
