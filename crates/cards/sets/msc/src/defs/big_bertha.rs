use crate::helpers::*;
use crate::ids::BIG_BERTHA;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Big Bertha: Vigilance
// Big Bertha enters with X +1/+1 counters on her.
// {1}{G}, {T}: Put a +1/+1 counter on Big Bertha.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BIG_BERTHA,
        "Big Bertha",
        "{X}{G}",
        &["Mutant", "Hero"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::Tap],
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("{1}{G}, {T}: Put a +1/+1 counter on Big Bertha."),
    )
}
