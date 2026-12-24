use crate::ids::SAUTEKH_IMMORTAL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Sautekh Immortal: Flash
// Elite Troops — This creature enters with a +1/+1 counter on it for each creature that died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAUTEKH_IMMORTAL,
        "Sautekh Immortal",
        "{2}{B}",
        &["Necron"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flash])
    // Rule 614.1c.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::creatures_died_this_turn(),
        condition: None,
    }))
}
