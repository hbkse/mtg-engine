use crate::helpers::{control_at_least, self_static};
use crate::ids::EARTH_RUMBLE_WRESTLERS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Earth Rumble Wrestlers: Reach
// This creature gets +1/+0 and has trample as long as you control a land creature or a land entered the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    let condition = || {
        Condition::Any(vec![
            control_at_least(
                ObjectFilter::creature().with(Predicate::Type(vec![CardType::Land])),
                1,
            ),
            // Rule 110.2: under your control as it entered.
            Condition::happened_this_turn(
                EventFilter::enters(ObjectFilter::permanent().with_type(CardType::Land))
                    .by(Who::You),
            ),
        ])
    };
    CardDefinition::creature(
        EARTH_RUMBLE_WRESTLERS,
        "Earth Rumble Wrestlers",
        "{3}{R/G}",
        &["Human", "Warrior", "Performer"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(self_static(
        condition(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(self_static(
        condition(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
}
