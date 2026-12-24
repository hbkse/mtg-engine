use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// "This token gets +2/+2 as long as an artifact entered the battlefield
/// under your control this turn." (Rule 110.2: under your control as it
/// entered.)
pub fn token() -> CardDefinition {
    creature("Human Knight", &[Color::White], &["Human", "Knight"], 2, 2).with_ability(
        Ability::as_long_as(
            Condition::happened_this_turn(
                EventFilter::enters(ObjectFilter::permanent().with_type(CardType::Artifact))
                    .by(Who::You),
            ),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        ),
    )
}
