use crate::ids::BLOODCRAZED_PALADIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Bloodcrazed Paladin: Flash
// This creature enters with a +1/+1 counter on it for each creature that died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODCRAZED_PALADIN,
        "Bloodcrazed Paladin",
        "{1}{B}",
        &["Vampire", "Knight"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flash])
    // Rule 614.1c.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::creatures_died_this_turn(),
        condition: None,
    }))
}
