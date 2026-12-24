use crate::helpers::*;
use crate::ids::TIZERUS_CHARGER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;

// Tizerus Charger: Escape—{4}{B}, Exile five other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
// This creature escapes with your choice of a +1/+1 counter or a flying counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIZERUS_CHARGER,
        "Tizerus Charger",
        "{2}{B}",
        &["Pegasus"],
        3,
        2,
    )
    .with_ability(Ability::escape("{4}{B}", 5))
    // Rules 702.138c / 614.12a / 122.1b: if it escaped, it enters with
    // one of them, chosen as it enters; otherwise with none.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounterChoice {
        options: vec![CounterKind::PlusOnePlusOne, named("flying")],
        count: Amount::IfElse {
            condition: Box::new(Condition::escaped()),
            then: Box::new(Amount::Fixed(1)),
            otherwise: Box::new(Amount::Fixed(0)),
        },
        repeats: false,
    }))
}
