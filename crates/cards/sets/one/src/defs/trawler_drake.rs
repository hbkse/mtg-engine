use crate::helpers::*;
use crate::ids::TRAWLER_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Trawler Drake: Flying
// This creature enters with an oil counter on it.
// This creature gets +1/+1 for each oil counter on it.
// Whenever you cast a noncreature spell, put an oil counter on this creature.
pub fn card() -> CardDefinition {
    let oil_count = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(oil()),
    };
    CardDefinition::creature(
        TRAWLER_DRAKE,
        "Trawler Drake",
        "{2}{U}",
        &["Phyrexian", "Drake"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: oil(),
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: oil_count(),
        toughness: oil_count(),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            put_counters(Objects::This, oil(), 1),
        )
        .with_text("Whenever you cast a noncreature spell, put an oil counter on this creature."),
    )
}
