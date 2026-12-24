use crate::helpers::*;
use crate::ids::PURRAJ_OF_URBORG;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Purraj of Urborg: Purraj has first strike as long as it's attacking.
// Whenever a player casts a black spell, you may pay {B}. If you do, put a +1/+1 counter on Purraj.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PURRAJ_OF_URBORG,
        "Purraj of Urborg",
        "{3}{B}{B}",
        &["Cat", "Warrior"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().attacking(),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().color(Color::Black)),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{B}"),
                    life: 0,
                },
                then: Some(Box::new(plus_one_counter(Objects::This))),
                otherwise: None,
            },
        )
        .with_text("Whenever a player casts a black spell, you may pay {B}. If you do, put a +1/+1 counter on Purraj."),
    )
}
