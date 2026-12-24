use crate::helpers::*;
use crate::ids::CANKER_ABOMINATION;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Canker Abomination: As this creature enters, choose an opponent. This creature enters with a -1/-1 counter on it for each creature that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CANKER_ABOMINATION,
        "Canker Abomination",
        "{2}{B/G}{B/G}",
        &["Treefolk", "Horror"],
        6,
        6,
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::Opponent))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: count(ObjectFilter::creature().controlled_by(ControllerFilter::ChosenPlayer)),
        condition: None,
    }))
}
