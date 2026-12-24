use crate::helpers::*;
use crate::ids::FRONTIER_MASTODON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Frontier Mastodon: Ferocious — This creature enters with a +1/+1 counter on it if you control a creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRONTIER_MASTODON,
        "Frontier Mastodon",
        "{2}{G}",
        &["Elephant"],
        3,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(ferocious()),
    }))
}
