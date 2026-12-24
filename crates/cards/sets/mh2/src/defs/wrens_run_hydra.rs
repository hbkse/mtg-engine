use crate::ids::WRENS_RUN_HYDRA;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Wren's Run Hydra: Reach
// This creature enters with X +1/+1 counters on it.
// Reinforce X—{X}{G}{G} ({X}{G}{G}, Discard this card: Put X +1/+1 counters on target creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WRENS_RUN_HYDRA,
        "Wren's Run Hydra",
        "{X}{G}",
        &["Hydra"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(Ability::reinforce(Amount::X, "{X}{G}{G}"))
}
