use crate::ids::GRIZZLY_GHOUL;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Grizzly Ghoul: Trample
// This creature enters with a +1/+1 counter on it for each creature that died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRIZZLY_GHOUL,
        "Grizzly Ghoul",
        "{2}{B}{G}",
        &["Zombie", "Bear"],
        4,
        3,
    )
    .with_keywords(&[Trample])
    // Rule 614.1c.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::creatures_died_this_turn(),
        condition: None,
    }))
}
