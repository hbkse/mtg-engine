use crate::helpers::*;
use crate::ids::DEARLY_DEPARTED;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;

// Dearly Departed: Flying
// As long as this creature is in your graveyard, each Human creature you control enters with an additional +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEARLY_DEPARTED,
        "Dearly Departed",
        "{4}{W}{W}",
        &["Spirit"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::as_long_as(
        Condition::this_card_in_your_graveyard(),
        StaticAbility::EntersWithCounters {
            filter: creatures_you_control().subtype("Human"),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            condition: None,
        },
    ))
}
