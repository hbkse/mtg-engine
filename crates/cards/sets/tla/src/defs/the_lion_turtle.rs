use crate::helpers::{all_colors, lessons, self_static};
use crate::ids::THE_LION_TURTLE;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// The Lion-Turtle: Reach, vigilance
// When The Lion-Turtle enters, you gain 3 life.
// The Lion-Turtle can't attack or block unless there are three or more Lesson cards in your graveyard.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_LION_TURTLE,
        "The Lion-Turtle",
        "{1}{G}{U}",
        &["Elder", "Cat", "Turtle"],
        3,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: 3.into(),
            },
        )
        .with_text("When The Lion-Turtle enters, you gain 3 life."),
    )
    .with_ability(self_static(
        Condition::Not(Box::new(lessons(3))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttackOrBlock,
        },
    ))
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
