use crate::helpers::*;
use crate::ids::THE_BLUE_SPIRIT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// The Blue Spirit: You may cast the first creature spell you cast each turn as though it had flash.
// Whenever a nontoken creature you control enters during combat, draw a card.
pub fn card() -> CardDefinition {
    // Until you've cast a creature spell this turn, the next one you cast is
    // the first (rule 601.2i: a spell becomes cast only once its costs are paid,
    // so the one being cast isn't counted yet).
    let none_cast_yet = Condition::Not(Box::new(Condition::happened_this_turn(EventFilter::cast(
        Who::You,
        ObjectFilter::spell().with_type(CardType::Creature),
    ))));
    CardDefinition::creature(
        THE_BLUE_SPIRIT,
        "The Blue Spirit",
        "{3}{U}",
        &["Human", "Rogue", "Ally"],
        2,
        4,
    )
    .legendary()
    .with_ability(Ability::as_long_as(
        none_cast_yet,
        StaticAbility::CastAsThoughFlash {
            spells: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::enters(creatures_you_control().token(false))),
                condition: Condition::DuringCombat {
                    before_blockers: false,
                },
            },
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a nontoken creature you control enters during combat, draw a card."),
    )
}
